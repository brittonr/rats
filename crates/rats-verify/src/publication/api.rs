//! Public-API extraction from Rust sources.
//!
//! The extractor follows the crate's own module and re-export graph from
//! `src/lib.rs`. It records exported names and kinds, not signatures: modules,
//! types, traits, functions, aliases, constants, statics, unions, public
//! struct fields, enum variants, trait members, and inherent public impl
//! members. Trait impl members and macro-generated members of non-identity
//! macros are outside the baseline and are documented in `ratcore/SEMVER.md`.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use syn::{Attribute, Expr, ExprLit, ImplItem, Item, Lit, Meta, UseTree, Visibility};

use super::SourceFile;

/// Macros that generate public identity newtypes in Ratcore.
pub const IDENTITY_MACROS: &[&str] = &["semantic_string_id", "string_id", "prompt_id"];

/// One exported public-API item kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ApiKind {
    /// A module.
    Module,
    /// A struct.
    Struct,
    /// An enum.
    Enum,
    /// A trait.
    Trait,
    /// A free function or inherent impl function.
    Fn,
    /// A type alias.
    Type,
    /// A constant.
    Const,
    /// A static.
    Static,
    /// A union.
    Union,
    /// A public struct field.
    Field,
    /// An enum variant.
    Variant,
    /// An explicit re-export whose target kind is not statically resolvable.
    Item,
}

impl ApiKind {
    /// Stable inventory label.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Module => "module",
            Self::Struct => "struct",
            Self::Enum => "enum",
            Self::Trait => "trait",
            Self::Fn => "fn",
            Self::Type => "type",
            Self::Const => "const",
            Self::Static => "static",
            Self::Union => "union",
            Self::Field => "field",
            Self::Variant => "variant",
            Self::Item => "item",
        }
    }

    /// Parses an inventory label.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        Some(match value {
            "module" => Self::Module,
            "struct" => Self::Struct,
            "enum" => Self::Enum,
            "trait" => Self::Trait,
            "fn" => Self::Fn,
            "type" => Self::Type,
            "const" => Self::Const,
            "static" => Self::Static,
            "union" => Self::Union,
            "field" => Self::Field,
            "variant" => Self::Variant,
            "item" => Self::Item,
            _ => return None,
        })
    }
}

/// One exported public-API path.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ApiItem {
    /// `::`-separated public path.
    pub path: String,
    /// Exported kind.
    pub kind: ApiKind,
}

impl ApiItem {
    /// Builds one item.
    #[must_use]
    pub fn new(path: impl Into<String>, kind: ApiKind) -> Self {
        Self {
            path: path.into(),
            kind,
        }
    }
}

/// Extracts the public API reachable from `src/lib.rs`.
///
/// # Errors
///
/// Returns a diagnostic naming the file and module when a source file is
/// missing, does not parse, or declares a module whose file cannot be resolved.
pub fn extract_public_api(files: &[SourceFile]) -> Result<Vec<ApiItem>, String> {
    let mut extractor = Extractor::new(files);
    extractor.run()
}

#[derive(Debug, Clone)]
struct ApiExport {
    kind: ApiKind,
    module: Option<String>,
}

#[derive(Debug, Clone)]
enum ImportKind {
    Glob,
    Name { name: String, alias: Option<String> },
}

#[derive(Debug, Clone)]
struct UseImport {
    segments: Vec<String>,
    kind: ImportKind,
}

#[derive(Debug, Default, Clone)]
struct Module {
    own: BTreeMap<String, ApiExport>,
    uses: Vec<UseImport>,
    children: BTreeMap<String, String>,
}

struct Extractor<'a> {
    files: HashMap<&'a str, &'a str>,
    modules: BTreeMap<String, Module>,
    module_files: BTreeMap<String, String>,
    exports: BTreeMap<String, BTreeMap<String, ApiExport>>,
    export_stack: HashSet<String>,
    loading: HashSet<String>,
}

impl<'a> Extractor<'a> {
    fn new(files: &'a [SourceFile]) -> Self {
        Self {
            files: files
                .iter()
                .map(|file| (file.path.as_str(), file.contents.as_str()))
                .collect(),
            modules: BTreeMap::new(),
            module_files: BTreeMap::new(),
            exports: BTreeMap::new(),
            export_stack: HashSet::new(),
            loading: HashSet::new(),
        }
    }

    fn run(&mut self) -> Result<Vec<ApiItem>, String> {
        self.load_module("", "src/lib.rs")?;
        let mut items = BTreeSet::new();
        self.emit("", "", 0, &mut items);
        Ok(items.into_iter().collect())
    }

    fn load_module(&mut self, key: &str, path: &str) -> Result<(), String> {
        if !self.loading.insert(key.to_string()) {
            return Ok(());
        }
        let Some(contents) = self.files.get(path) else {
            return Err(format!("{path}: source file was not supplied"));
        };
        let parsed = syn::parse_file(contents).map_err(|error| format!("{path}: {error}"))?;
        self.modules.entry(key.to_string()).or_default();
        self.module_files.insert(key.to_string(), path.to_string());
        self.load_items(key, &parsed.items)?;
        self.loading.remove(key);
        Ok(())
    }

    fn load_items(&mut self, key: &str, items: &[Item]) -> Result<(), String> {
        for item in items {
            if is_cfg_test(item_attributes(item)) {
                continue;
            }
            match item {
                Item::Mod(module) => {
                    let name = module.ident.to_string();
                    let child = child_key(key, &name);
                    self.modules
                        .entry(key.to_string())
                        .or_default()
                        .children
                        .insert(name.clone(), child.clone());
                    if is_public(&module.vis) {
                        self.modules.entry(key.to_string()).or_default().own.insert(
                            name.clone(),
                            ApiExport {
                                kind: ApiKind::Module,
                                module: Some(child.clone()),
                            },
                        );
                    }
                    if let Some((_, body)) = &module.content {
                        self.modules.entry(child.clone()).or_default();
                        self.load_items(&child, body)?;
                    } else {
                        let parent_path = self.module_path(key)?;
                        let resolved = self.resolve_module_file(
                            &parent_path,
                            &name,
                            path_attribute(module_attributes(item)),
                        )?;
                        self.load_module(&child, &resolved)?;
                    }
                }
                Item::Use(use_item) if is_public(&use_item.vis) => {
                    let imports = flatten_use(&use_item.tree, &mut Vec::new());
                    self.modules
                        .entry(key.to_string())
                        .or_default()
                        .uses
                        .extend(imports);
                }
                Item::Struct(item_struct) => {
                    let name = item_struct.ident.to_string();
                    self.own(key, &name, ApiKind::Struct, None);
                    for field in &item_struct.fields {
                        if let Some(ident) = &field.ident
                            && is_public(&field.vis)
                        {
                            self.own(key, &format!("{name}::{ident}"), ApiKind::Field, None);
                        }
                    }
                }
                Item::Enum(item_enum) => {
                    let name = item_enum.ident.to_string();
                    self.own(key, &name, ApiKind::Enum, None);
                    for variant in &item_enum.variants {
                        self.own(
                            key,
                            &format!("{name}::{}", variant.ident),
                            ApiKind::Variant,
                            None,
                        );
                    }
                }
                Item::Trait(item_trait) => {
                    let name = item_trait.ident.to_string();
                    self.own(key, &name, ApiKind::Trait, None);
                    for member in &item_trait.items {
                        let (member_name, kind) = match member {
                            syn::TraitItem::Fn(member) => {
                                (member.sig.ident.to_string(), ApiKind::Fn)
                            }
                            syn::TraitItem::Const(member) => {
                                (member.ident.to_string(), ApiKind::Const)
                            }
                            syn::TraitItem::Type(member) => {
                                (member.ident.to_string(), ApiKind::Type)
                            }
                            _ => continue,
                        };
                        self.own(key, &format!("{name}::{member_name}"), kind, None);
                    }
                }
                Item::Type(item_type) => {
                    self.own(key, &item_type.ident.to_string(), ApiKind::Type, None);
                }
                Item::Fn(item_fn) => {
                    self.own(key, &item_fn.sig.ident.to_string(), ApiKind::Fn, None);
                }
                Item::Const(item_const) => {
                    self.own(key, &item_const.ident.to_string(), ApiKind::Const, None);
                }
                Item::Static(item_static) => {
                    self.own(key, &item_static.ident.to_string(), ApiKind::Static, None);
                }
                Item::Union(item_union) => {
                    self.own(key, &item_union.ident.to_string(), ApiKind::Union, None);
                }
                Item::Impl(item_impl) if item_impl.trait_.is_none() => {
                    let Some(label) = type_label(&item_impl.self_ty) else {
                        continue;
                    };
                    for member in &item_impl.items {
                        match member {
                            ImplItem::Fn(member) if is_public(&member.vis) => {
                                self.own(
                                    key,
                                    &format!("{label}::{}", member.sig.ident),
                                    ApiKind::Fn,
                                    None,
                                );
                            }
                            ImplItem::Const(member) if is_public(&member.vis) => {
                                self.own(
                                    key,
                                    &format!("{label}::{}", member.ident),
                                    ApiKind::Const,
                                    None,
                                );
                            }
                            ImplItem::Type(member) if is_public(&member.vis) => {
                                self.own(
                                    key,
                                    &format!("{label}::{}", member.ident),
                                    ApiKind::Type,
                                    None,
                                );
                            }
                            _ => {}
                        }
                    }
                }
                Item::Macro(item_macro) => {
                    for (name, kind) in identity_macro_items(&item_macro.mac) {
                        self.own(key, &name, kind, None);
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn own(&mut self, key: &str, name: &str, kind: ApiKind, module: Option<String>) {
        self.modules
            .entry(key.to_string())
            .or_default()
            .own
            .insert(name.to_string(), ApiExport { kind, module });
    }

    fn module_path(&self, key: &str) -> Result<String, String> {
        self.module_files
            .get(key)
            .cloned()
            .ok_or_else(|| format!("module '{key}' has no source path"))
    }

    fn resolve_module_file(
        &self,
        current_path: &str,
        name: &str,
        path_attribute: Option<String>,
    ) -> Result<String, String> {
        let directory = parent_path(current_path).unwrap_or_default();
        let stem = file_stem(current_path);
        let mut candidates = Vec::new();
        if let Some(attribute) = path_attribute {
            candidates.push(normalize_path(&format!("{directory}/{attribute}")));
        } else {
            if stem != "mod" && stem != "lib" {
                candidates.push(format!("{directory}/{stem}/{name}.rs"));
                candidates.push(format!("{directory}/{stem}/{name}/mod.rs"));
            }
            candidates.push(format!("{directory}/{name}.rs"));
            candidates.push(format!("{directory}/{name}/mod.rs"));
        }
        for candidate in &candidates {
            if self.files.contains_key(candidate.as_str()) {
                return Ok(candidate.clone());
            }
        }
        Err(format!(
            "{current_path}: module '{name}' has no source file (tried {})",
            candidates.join(", ")
        ))
    }

    fn exports(&mut self, key: &str) -> BTreeMap<String, ApiExport> {
        if let Some(cached) = self.exports.get(key) {
            return cached.clone();
        }
        if !self.export_stack.insert(key.to_string()) {
            return BTreeMap::new();
        }
        let module = self.modules.get(key).cloned().unwrap_or_default();
        let mut out = module.own;
        for import in &module.uses {
            let target = self.resolve_module(key, &import.segments);
            match &import.kind {
                ImportKind::Glob => {
                    if let Some(target) = target {
                        for (name, export) in self.exports(&target) {
                            out.entry(name).or_insert(export);
                        }
                    }
                }
                ImportKind::Name { name, alias } => {
                    let target_exports = target
                        .as_deref()
                        .map(|target| self.exports(target))
                        .unwrap_or_default();
                    let imported = target_exports
                        .get(name)
                        .cloned()
                        .or_else(|| {
                            target.as_deref().and_then(|target| {
                                self.modules
                                    .get(target)
                                    .and_then(|module| module.children.get(name))
                                    .map(|child| ApiExport {
                                        kind: ApiKind::Module,
                                        module: Some(child.clone()),
                                    })
                            })
                        })
                        .unwrap_or(ApiExport {
                            kind: ApiKind::Item,
                            module: None,
                        });
                    let public_name = alias.as_deref().unwrap_or(name);
                    out.insert(public_name.to_string(), imported);
                    let member_prefix = format!("{name}::");
                    for (member, export) in &target_exports {
                        if let Some(member_name) = member.strip_prefix(&member_prefix) {
                            out.insert(format!("{public_name}::{member_name}"), export.clone());
                        }
                    }
                }
            }
        }
        self.export_stack.remove(key);
        self.exports.insert(key.to_string(), out.clone());
        out
    }

    fn resolve_module(&self, current: &str, segments: &[String]) -> Option<String> {
        let mut key = String::new();
        let mut index = 0;
        match segments.first().map(String::as_str) {
            Some("crate") => {
                index = 1;
            }
            Some("self") => {
                key = current.to_string();
                index = 1;
            }
            Some("super") => {
                key = current.to_string();
                while segments.get(index).map(String::as_str) == Some("super") {
                    key = parent_key(&key);
                    index += 1;
                }
            }
            Some(_) => {
                key = current.to_string();
            }
            None => return Some(current.to_string()),
        }
        for segment in segments.iter().skip(index) {
            if matches!(segment.as_str(), "self" | "super" | "crate") {
                return None;
            }
            let child = self.modules.get(&key)?.children.get(segment)?;
            key = child.clone();
        }
        Some(key)
    }

    fn emit(&mut self, key: &str, prefix: &str, depth: usize, out: &mut BTreeSet<ApiItem>) {
        if depth > 32 {
            return;
        }
        for (name, export) in self.exports(key) {
            let path = if prefix.is_empty() {
                name.clone()
            } else {
                format!("{prefix}::{name}")
            };
            out.insert(ApiItem {
                path: path.clone(),
                kind: export.kind,
            });
            if export.kind == ApiKind::Module
                && let Some(module) = export.module
            {
                self.emit(&module, &path, depth + 1, out);
            }
        }
    }
}

fn child_key(parent: &str, name: &str) -> String {
    if parent.is_empty() {
        name.to_string()
    } else {
        format!("{parent}::{name}")
    }
}

fn parent_key(key: &str) -> String {
    key.rsplit_once("::")
        .map_or_else(String::new, |(parent, _)| parent.to_string())
}

fn parent_path(path: &str) -> Option<String> {
    path.rsplit_once('/').map(|(parent, _)| parent.to_string())
}

fn file_stem(path: &str) -> String {
    let name = path.rsplit_once('/').map_or(path, |(_, name)| name);
    name.strip_suffix(".rs").unwrap_or(name).to_string()
}

fn normalize_path(path: &str) -> String {
    let mut parts = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            value => parts.push(value),
        }
    }
    parts.join("/")
}

fn is_public(visibility: &Visibility) -> bool {
    matches!(visibility, Visibility::Public(_))
}

fn is_cfg_test(attributes: &[Attribute]) -> bool {
    attributes.iter().any(|attribute| {
        attribute.path().is_ident("cfg")
            && attribute.meta.require_list().is_ok_and(|list| {
                list.tokens
                    .to_string()
                    .split(|character: char| !character.is_alphanumeric() && character != '_')
                    .any(|token| token == "test")
            })
    })
}

fn path_attribute(attributes: &[Attribute]) -> Option<String> {
    attributes.iter().find_map(|attribute| {
        if !attribute.path().is_ident("path") {
            return None;
        }
        let Meta::NameValue(value) = &attribute.meta else {
            return None;
        };
        let Expr::Lit(ExprLit {
            lit: Lit::Str(value),
            ..
        }) = &value.value
        else {
            return None;
        };
        Some(value.value())
    })
}

fn flatten_use(tree: &UseTree, prefix: &mut Vec<String>) -> Vec<UseImport> {
    let mut imports = Vec::new();
    match tree {
        UseTree::Path(path) => {
            prefix.push(path.ident.to_string());
            imports.extend(flatten_use(&path.tree, prefix));
            prefix.pop();
        }
        UseTree::Name(name) => imports.push(UseImport {
            segments: prefix.clone(),
            kind: ImportKind::Name {
                name: name.ident.to_string(),
                alias: None,
            },
        }),
        UseTree::Rename(rename) => imports.push(UseImport {
            segments: prefix.clone(),
            kind: ImportKind::Name {
                name: rename.ident.to_string(),
                alias: Some(rename.rename.to_string()),
            },
        }),
        UseTree::Glob(_) => imports.push(UseImport {
            segments: prefix.clone(),
            kind: ImportKind::Glob,
        }),
        UseTree::Group(group) => {
            for item in &group.items {
                imports.extend(flatten_use(item, prefix));
            }
        }
    }
    imports
}

fn type_label(item_type: &syn::Type) -> Option<String> {
    match item_type {
        syn::Type::Path(path) => path
            .path
            .segments
            .last()
            .map(|segment| segment.ident.to_string()),
        syn::Type::Reference(reference) => type_label(&reference.elem),
        syn::Type::Group(group) => type_label(&group.elem),
        syn::Type::Paren(paren) => type_label(&paren.elem),
        _ => None,
    }
}

fn identity_macro_items(mac: &syn::Macro) -> Vec<(String, ApiKind)> {
    let Some(name) = mac
        .path
        .segments
        .last()
        .map(|segment| segment.ident.to_string())
    else {
        return Vec::new();
    };
    if !IDENTITY_MACROS.contains(&name.as_str()) {
        return Vec::new();
    }
    if let Ok(file) = syn::parse2::<syn::File>(mac.tokens.clone()) {
        return file
            .items
            .into_iter()
            .filter_map(|item| match item {
                Item::Struct(item) if is_public(&item.vis) => {
                    Some((item.ident.to_string(), ApiKind::Struct))
                }
                Item::Enum(item) if is_public(&item.vis) => {
                    Some((item.ident.to_string(), ApiKind::Enum))
                }
                Item::Type(item) if is_public(&item.vis) => {
                    Some((item.ident.to_string(), ApiKind::Type))
                }
                _ => None,
            })
            .collect();
    }
    let tokens = mac.tokens.to_string();
    let last = tokens
        .split(|character: char| !character.is_alphanumeric() && character != '_')
        .filter(|word| word.chars().next().is_some_and(char::is_uppercase))
        .next_back();
    last.map_or_else(Vec::new, |name| vec![(name.to_string(), ApiKind::Struct)])
}

fn item_attributes(item: &Item) -> &[Attribute] {
    match item {
        Item::Const(item) => &item.attrs,
        Item::Enum(item) => &item.attrs,
        Item::ExternCrate(item) => &item.attrs,
        Item::Fn(item) => &item.attrs,
        Item::ForeignMod(item) => &item.attrs,
        Item::Impl(item) => &item.attrs,
        Item::Macro(item) => &item.attrs,
        Item::Mod(item) => &item.attrs,
        Item::Static(item) => &item.attrs,
        Item::Struct(item) => &item.attrs,
        Item::Trait(item) => &item.attrs,
        Item::TraitAlias(item) => &item.attrs,
        Item::Type(item) => &item.attrs,
        Item::Union(item) => &item.attrs,
        Item::Use(item) => &item.attrs,
        _ => &[],
    }
}

fn module_attributes(item: &Item) -> &[Attribute] {
    match item {
        Item::Mod(item) => &item.attrs,
        _ => &[],
    }
}
