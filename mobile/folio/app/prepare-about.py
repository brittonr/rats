#!/usr/bin/env python3
"""Generate Folio's offline About assets: version, privacy policy and licences.

    python3 mobile/folio/app/prepare-about.py OUT VERSION_NAME VERSION_CODE [RUST_TARGET ...]

OUT is an Android asset root. This writes only OUT/about/index.html,
privacy.html, licenses.html and style.css. The three pages load each other and
the stylesheet from file:///android_asset/about/ and never use the network.
Pass a build staging directory: the app's about/ directory holds the source
Markdown, stylesheet and standard licence texts, and is not an output root.

The licence page covers Folio, the Folio engine, the bundled fonts, the
hyphenation patterns and every Rust crate linked into the Android library. The
crate set is the union of normal dependencies for the given targets, using
`cargo metadata --offline --locked --filter-platform`; build, dev and
proc-macro dependencies are ignored. A dependency without a usable licence
text fails the run instead of producing an incomplete or invented notice.
"""
import argparse
import hashlib
import html
import json
import os
import pathlib
import re
import subprocess
import sys
from urllib.parse import quote

try:
    import tomllib
except ModuleNotFoundError:  # pragma: no cover - build hosts use 3.11+
    sys.exit("prepare-about: Python 3.11 or newer is required (for tomllib)")

APP = pathlib.Path(__file__).resolve().parent
REPO = APP.parents[2]
ABOUT = APP / "about"
ASSETS = APP / "assets"
STANDARDS = ABOUT / "standards"
DEFAULT_TARGETS = ("aarch64-linux-android", "x86_64-linux-android")
TARGET = re.compile(r"^[a-z0-9_]+(?:-[a-z0-9_]+)+$")
LICENCE_FILE = re.compile(r"^(licen[cs]e|copying|notice|copyright|unlicense)", re.IGNORECASE)
LICENCE_ONLY = re.compile(r"^(licen[cs]e|copying|unlicense)", re.IGNORECASE)
# A crate that can only be shipped under one of these is not usable here.
COPYLEFT = re.compile(r"^(A?GPL|LGPL|SSPL|EUPL|OSL|CDDL|CPAL)", re.IGNORECASE)
# First-party crates get no third-party entry. folio-engine has its own Apache
# section; every other in-repo crate is MIT and covered by the Rats licence
# section below. Anything else fails closed until it is given a notice.
LOCAL_COVERED = {
    "folio-reader",
    "folio-engine",
    "iced-widgets",
    "ratcore",
    "rats-sim",
}


def fail(message):
    raise SystemExit("prepare-about: " + message)


def read_required(path, what):
    try:
        text = path.read_text(encoding="utf-8", errors="replace")
    except OSError as error:
        fail(f"cannot read {what} at {path}: {error}")
    if not text.strip():
        fail(f"{what} at {path} is empty")
    return text


# SPDX licence expressions, reduced to their alternatives (OR of ANDs).

def alternatives(expression):
    tokens = re.findall(r"\(|\)|[^\s()]+", expression.replace("/", " OR "))
    position = 0

    def peek():
        return tokens[position] if position < len(tokens) else None

    def take():
        nonlocal position
        if position >= len(tokens):
            raise ValueError(f"unexpected end of {expression!r}")
        position += 1
        return tokens[position - 1]

    def atom():
        token = take()
        if token == "(":
            result = disjunction()
            if take() != ")":
                raise ValueError(f"unbalanced parentheses in {expression!r}")
            return result
        if token in ("AND", "OR", "WITH", ")"):
            raise ValueError(f"unexpected {token} in {expression!r}")
        names = {token}
        if peek() == "WITH":
            take()
            names.add(take())
        return [frozenset(names)]

    def conjunction():
        result = atom()
        while peek() == "AND":
            take()
            right = atom()
            result = [left | other for left in result for other in right]
        return result

    def disjunction():
        result = conjunction()
        while peek() == "OR":
            take()
            result = result + conjunction()
        return result

    if not tokens:
        raise ValueError("empty licence expression")
    result = disjunction()
    if position != len(tokens):
        raise ValueError(f"trailing tokens in {expression!r}")
    return result


def usable_without_copyleft(expression):
    return any(
        not any(COPYLEFT.match(name) for name in alternative)
        for alternative in alternatives(expression)
    )


def version_key(version):
    return [(0, int(part)) if part.isdigit() else (1, part)
            for part in re.split(r"[.+-]", version)]


def is_proc_macro(package):
    kinds = [set(target.get("kind") or []) for target in package.get("targets") or []]
    has_proc = any("proc-macro" in kind for kind in kinds)
    normal = {"lib", "rlib", "dylib", "staticlib", "cdylib"}
    return has_proc and not any(kind & normal for kind in kinds)


# Cargo metadata.

def metadata(target):
    cargo = os.environ.get("CARGO", "cargo")
    command = [
        cargo, "metadata", "--offline", "--locked", "--format-version", "1",
        "--filter-platform", target, "--manifest-path", str(APP / "Cargo.toml"),
    ]
    try:
        result = subprocess.run(
            command, cwd=APP, capture_output=True, text=True, encoding="utf-8")
    except FileNotFoundError:
        fail(f"cargo not found ({cargo}); set CARGO or put cargo on PATH")
    if result.returncode != 0:
        detail = (result.stderr or result.stdout).strip()
        fail(f"cargo metadata failed for {target}:\n{detail}")
    try:
        data = json.loads(result.stdout)
    except json.JSONDecodeError as error:
        fail(f"cargo metadata returned invalid JSON for {target}: {error}")
    if not data.get("resolve") or not data["resolve"].get("root"):
        fail(f"cargo metadata has no resolved root for {target}")
    return data


def linked_packages(data):
    packages = {package["id"]: package for package in data["packages"]}
    nodes = {node["id"]: node for node in data["resolve"]["nodes"]}
    root = data["resolve"]["root"]
    seen = set()
    stack = [root]
    while stack:
        package_id = stack.pop()
        package = packages.get(package_id)
        if package is None or (package_id != root and is_proc_macro(package)):
            continue
        node = nodes.get(package_id)
        if node is None:
            continue
        for dependency in node.get("deps") or []:
            normal = any(kind.get("kind") is None for kind in dependency.get("dep_kinds") or [])
            if normal and dependency["pkg"] not in seen:
                seen.add(dependency["pkg"])
                stack.append(dependency["pkg"])
    return [
        package for package_id, package in packages.items()
        if package_id in seen and package_id != root and not is_proc_macro(package)
    ]


# Licence files, including a workspace root's files when Cargo inherits them.

def workspace_root(directory):
    current = directory
    while True:
        manifest = current / "Cargo.toml"
        if manifest.is_file():
            try:
                data = tomllib.loads(manifest.read_text(encoding="utf-8"))
            except (OSError, tomllib.TOMLDecodeError):
                data = {}
            if "workspace" in data:
                return current
        if current.parent == current:
            return None
        current = current.parent


def inherited(value):
    return isinstance(value, dict) and value.get("workspace") is True


def collect_licence_files(directory, prefix=""):
    found = []
    if not directory.is_dir():
        return found
    for entry in sorted(directory.iterdir()):
        if entry.is_file() and LICENCE_FILE.match(entry.name):
            found.append((prefix + entry.name, entry))
    for name in ("LICENSES", "licenses"):
        root = directory / name
        if root.is_dir():
            for entry in sorted(root.rglob("*")):
                if entry.is_file():
                    found.append((prefix + str(entry.relative_to(directory)), entry))
    return found


def licence_files(package):
    directory = pathlib.Path(package["manifest_path"]).parent
    found = collect_licence_files(directory)
    named = package.get("license_file")
    if named:
        path = pathlib.Path(named)
        if not path.is_absolute():
            path = directory / path
        if path.is_file():
            try:
                display = str(path.relative_to(directory))
            except ValueError:
                display = path.name
            found.append((display, path))
    manifest = directory / "Cargo.toml"
    if manifest.is_file():
        try:
            data = tomllib.loads(manifest.read_text(encoding="utf-8"))
        except (OSError, tomllib.TOMLDecodeError):
            data = {}
        package_data = data.get("package") or {}
        if inherited(package_data.get("license")) or inherited(package_data.get("license-file")):
            root = workspace_root(directory)
            if root is not None and root != directory:
                found.extend(collect_licence_files(root, "repository root: "))
    unique = {}
    for display, path in found:
        unique[str(path.resolve())] = (display, path)
    return [unique[key] for key in sorted(unique)]


def author_names(package):
    names = []
    for author in package.get("authors") or []:
        name = re.sub(r"\s*<[^>]*>", "", author).strip()
        if name:
            names.append(name)
    return ", ".join(names)


def fallback_text(name, package):
    path = STANDARDS / f"{name}.txt"
    text = read_required(path, f"standard {name} licence text")
    if name == "MIT":
        holders = author_names(package) or f"the {package['name']} authors"
        needle = "Copyright (c) <year> <copyright holders>"
        if needle not in text:
            fail(f"standard MIT text at {path} has no copyright placeholder")
        text = text.replace(needle, f"Copyright (c) {holders}", 1)
    return text


def usable_texts(package, standard_used):
    files = []
    for display, path in licence_files(package):
        text = path.read_text(encoding="utf-8", errors="replace")
        if text.strip():
            files.append((display, text))
    licensed, notices = [], []
    for item in files:
        parts = item[0].split(": ")[-1].split("/")
        if (any(part.lower() in ("licenses", "licences") for part in parts[:-1])
                or LICENCE_ONLY.match(parts[-1])):
            licensed.append(item)
        else:
            notices.append(item)
    texts = licensed
    expression = package.get("license")
    if not licensed:
        if not expression:
            fail(f"{package['name']} {package['version']} has no licence expression and no licence text")
        try:
            names = sorted({name for alternative in alternatives(expression) for name in alternative})
        except ValueError as error:
            fail(f"{package['name']} {package['version']} has an unreadable licence expression {expression!r}: {error}")
        for name in names:
            texts.append((f"{name} (standard text)", fallback_text(name, package)))
            standard_used.append(f"{package['name']} {package['version']}: {name}")
    return texts + notices


# Sources and HTML.

def safe_href(url):
    return url.startswith("https://") or url.startswith("http://")


def source(package):
    source_id = package.get("source") or ""
    if source_id.startswith("registry+"):
        url = f"https://crates.io/crates/{quote(package['name'])}/{quote(package['version'])}"
        return url, url
    if source_id.startswith("git+"):
        url, _, commit = source_id[len("git+"):].partition("#")
        url = url.split("?")[0]
        label = f"{url} (commit {commit[:12]})" if commit else url
        return label, url if safe_href(url) else ""
    repository = package.get("repository") or ""
    if safe_href(repository):
        return repository, repository
    return "", ""


def inline(text):
    out, position = [], 0
    for match in re.finditer(r"\[([^\]]+)\]\(([^)\s]+)\)|\*\*([^*]+)\*\*", text):
        out.append(html.escape(text[position:match.start()]))
        if match.group(1) is not None:
            out.append(
                f'<a href="{html.escape(match.group(2))}">{html.escape(match.group(1))}</a>')
        else:
            out.append(f"<strong>{html.escape(match.group(3))}</strong>")
        position = match.end()
    out.append(html.escape(text[position:]))
    result = "".join(out)
    plain = re.sub(r"<[^>]+>", "", result).replace("&lt;", "").replace("&gt;", "")
    if re.search(r"[*_`<>\[\]]", plain):
        fail(f"unsupported Markdown in privacy text: {text!r}")
    return result


def markdown(source_text):
    blocks, paragraph, items = [], [], []

    def flush():
        if paragraph:
            blocks.append(f'<p>{inline(" ".join(paragraph))}</p>')
            paragraph.clear()
        if items:
            blocks.append("<ul>" + "".join(f"<li>{inline(item)}</li>" for item in items) + "</ul>")
            items.clear()

    for line in source_text.splitlines():
        stripped = line.strip()
        if not stripped:
            flush()
        elif re.match(r"^(#{3,}|\d+\.\s|[*+]\s|>|```|\|)", stripped):
            fail(f"unsupported Markdown line in privacy text: {line!r}")
        elif stripped.startswith("## "):
            flush()
            blocks.append(f"<h2>{inline(stripped[3:])}</h2>")
        elif stripped.startswith("# "):
            flush()
            blocks.append(f"<h1>{inline(stripped[2:])}</h1>")
        elif stripped.startswith("- "):
            if paragraph:
                flush()
            items.append(stripped[2:])
        elif items and line.startswith("  "):
            items[-1] += " " + stripped
        else:
            if items:
                flush()
            paragraph.append(stripped)
    flush()
    return "\n".join(blocks)


CSP = ("default-src 'none'; style-src 'self' file:; img-src 'none'; "
       "font-src 'none'; script-src 'none'; connect-src 'none'; "
       "base-uri 'none'; form-action 'none'")


def page(title, body, back=True):
    link = '<p class="back"><a href="index.html">\u2039 About Folio</a></p>\n' if back else ""
    return f"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
<meta name="color-scheme" content="light dark">
<meta name="referrer" content="no-referrer">
<meta http-equiv="Content-Security-Policy" content="{CSP}">
<title>{html.escape(title)}</title>
<link rel="stylesheet" href="style.css">
</head>
<body>
<main>
{link}{body}
</main>
</body>
</html>
"""


def pre(text, anchor=None):
    attribute = f' id="{anchor}"' if anchor else ""
    return f"<pre{attribute}>{html.escape(text.strip(), quote=False)}</pre>"


def normalized(text):
    return text.replace("\r\n", "\n").replace("\r", "\n").strip()


def add_texts(texts, label, first_use, parts):
    if not texts:
        fail(f"{label} has no usable licence text")
    for name, text in texts:
        clean = normalized(text)
        if not clean:
            continue
        digest = hashlib.sha256(clean.encode("utf-8")).hexdigest()[:16]
        if digest in first_use:
            parts.append(
                f'<p class="file">{html.escape(name)}: same text as '
                f'<a href="#text-{digest}">{html.escape(first_use[digest])}</a></p>')
        else:
            first_use[digest] = label
            parts.append(f'<p class="file">{html.escape(name)}</p>')
            parts.append(pre(text, f"text-{digest}"))


def index_page(version_name, version_code):
    body = f"""<h1>Folio</h1>
<p class="meta">Version {html.escape(version_name)} ({html.escape(version_code)})</p>
<p>An EPUB reader for Android and foldable phones, with careful typography,
two-page spreads, and reading or listening without an account.</p>
<p>Folio has no advertising, analytics or crash reporting, and it sends
nothing to its developer. Its own network requests go only to the library
sources and audio servers you add, and to addresses their catalogs provide.
Speech is handed to an installed on-device Android speech voice.</p>
<ul class="links">
<li><a href="privacy.html">Privacy policy</a></li>
<li><a href="licenses.html">Open-source licences</a></li>
</ul>"""
    return page("About Folio", body, back=False)


def privacy_page():
    body = markdown(read_required(ABOUT / "PRIVACY.md", "canonical privacy policy"))
    return page("Folio privacy policy", body)


def licence_texts(path, what):
    return [(path.name, read_required(path, what))]


def iced_icon_notices(packages):
    graphics = [package for package in packages if package["name"] == "iced_graphics"]
    if len(graphics) != 1:
        fail("expected one iced_graphics package for the embedded font notices")
    checkout = pathlib.Path(graphics[0]["manifest_path"]).parent
    icons = checkout / "fonts" / "Iced-Icons.ttf"
    digest = hashlib.sha256(icons.read_bytes()).hexdigest() if icons.is_file() else None
    if digest != "2289860dbd2201295bf451deb155561abf4b1fb06899d6f1f81eb294bfebb7ec":
        fail("Iced-Icons.ttf changed; check the embedded glyphs and their licences")
    return (licence_texts(ABOUT / "fonts" / "Iced-Icons-OFL.txt", "icon font licence")
            + licence_texts(checkout.parent / "LICENSE", "Iced licence"))


def licences_page(packages, targets):
    root_license = REPO / "LICENSE"
    engine_license = APP.parent / "engine" / "LICENSE-APACHE"
    literata = ASSETS / "fonts" / "Literata-OFL.txt"
    fira = ABOUT / "fonts" / "FiraSans-OFL.txt"
    hyphenation = ASSETS / "hyphenation" / "NOTICE.txt"

    first_use = {}
    standard_used = []
    third_party = []
    for package in packages:
        if package.get("source") is None:
            if package["name"] not in LOCAL_COVERED:
                fail(f"local dependency {package['name']} {package['version']} has no About attribution")
            continue
        third_party.append(package)
    third_party.sort(key=lambda package: (package["name"], version_key(package["version"])))

    parts = [
        "<h1>Open-source licences</h1>",
        "<p>Folio is built on the work of many open-source projects. Their licences and notices follow.</p>",
        '<ul class="toc">',
        '<li><a href="#folio">Folio</a></li>',
        '<li><a href="#engine">Folio engine</a></li>',
        '<li><a href="#fonts">Fonts</a></li>',
        '<li><a href="#hyphenation">Hyphenation patterns</a></li>',
        f'<li><a href="#crates">Rust crates ({len(third_party)})</a></li>',
        "</ul>",
        '<section id="folio"><h2>Folio</h2>',
        '<p class="meta">MIT License</p>',
        "<p>Folio is the EPUB reader in the Rats repository. Its Android shell and Iced reader are MIT-licensed, "
        "as are the shared in-repo crates it links: ratcore, iced-widgets and rats-sim.</p>",
    ]
    add_texts(licence_texts(root_license, "Rats licence"), "Folio", first_use, parts)
    parts += [
        "</section>",
        '<section id="engine"><h2>Folio engine</h2>',
        '<p class="meta">Apache License 2.0</p>',
        '<p>The EPUB, library, synchronization and narration engine was extracted from Folio\'s '
        'GPUI implementation at <a href="https://github.com/brittonr/epub-gpui">github.com/brittonr/epub-gpui</a> '
        "and is distributed here under Apache-2.0.</p>",
    ]
    add_texts(licence_texts(engine_license, "Folio engine licence"), "Folio engine", first_use, parts)
    parts += [
        "</section>",
        '<section id="fonts"><h2>Fonts</h2>',
        "<h3>Literata</h3><p class=\"meta\">Book text · SIL Open Font License 1.1</p>",
    ]
    add_texts(licence_texts(literata, "Literata licence"), "Literata", first_use, parts)
    parts.append(
        '<h3>Fira Sans</h3><p class="meta">Interface text embedded by Iced · SIL Open Font License 1.1</p>')
    add_texts(licence_texts(fira, "Fira Sans licence"), "Fira Sans", first_use, parts)
    parts.append(
        '<h3>Iced Icons</h3><p class="meta">Font Awesome outlines via Fontello, with the Iced mark</p>')
    add_texts(iced_icon_notices(third_party), "Iced Icons", first_use, parts)
    parts += [
        "</section>",
        '<section id="hyphenation"><h2>Hyphenation patterns</h2>',
        "<p>Folio uses the vendored Knuth–Liang patterns from the hyph-utf8 project. "
        "The notice records each pattern file's licence and attribution.</p>",
    ]
    add_texts(
        [("NOTICE.txt", read_required(hyphenation, "hyphenation notice"))],
        "Hyphenation patterns", first_use, parts)
    parts += [
        "</section>",
        '<section id="crates"><h2>Rust crates</h2>',
        f"<p>These are the {len(third_party)} third-party Rust crates linked into the Android "
        f"library for {html.escape(', '.join(targets))}. Build, development and proc-macro "
        "dependencies are not part of the shipped library and are not listed.</p>",
    ]
    for package in third_party:
        label = f"{package['name']} {package['version']}"
        anchor = "crate-" + re.sub(r"[^A-Za-z0-9]+", "-", label).strip("-").lower()
        expression = package.get("license")
        try:
            if expression and not usable_without_copyleft(expression):
                fail(f"{label} has no usable non-copyleft licence option ({expression})")
        except ValueError as error:
            fail(f"{label} has an unreadable licence expression {expression!r}: {error}")
        source_label, source_href = source(package)
        meta = [html.escape(expression or "Included licence files")]
        authors = author_names(package)
        if authors:
            meta.append("by " + html.escape(authors))
        if source_label:
            if source_href:
                meta.append(f'<a href="{html.escape(source_href)}">{html.escape(source_label)}</a>')
            else:
                meta.append(html.escape(source_label))
        parts.append(f'<article id="{anchor}"><h3>{html.escape(label)}</h3>')
        parts.append('<p class="meta">' + " · ".join(meta) + "</p>")
        add_texts(usable_texts(package, standard_used), label, first_use, parts)
        parts.append("</article>")
    parts.append("</section>")
    if not third_party:
        fail("no third-party crates were resolved")
    stats = {
        "crates": len(third_party),
        "unique": len(first_use),
        "standard": standard_used,
    }
    return page("Open-source licences · Folio", "\n".join(parts)), stats


def main():
    parser = argparse.ArgumentParser(
        description=__doc__,
        formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("out", type=pathlib.Path, help="Android asset root")
    parser.add_argument("version_name", help="version name shown on the About page")
    parser.add_argument("version_code", help="version code shown on the About page")
    parser.add_argument("targets", nargs="*", help="Rust target triples (default: ARM64 and x86_64 Android)")
    args = parser.parse_args()

    version_name = args.version_name.strip()
    version_code = args.version_code.strip()
    if not version_name or any(ord(character) < 32 for character in version_name):
        fail("VERSION_NAME must be non-empty and contain no control characters")
    if not version_code.isdigit() or int(version_code) < 1:
        fail("VERSION_CODE must be a positive integer")
    targets = tuple(dict.fromkeys(args.targets or DEFAULT_TARGETS))
    for target in targets:
        if not TARGET.match(target):
            fail(f"invalid Rust target triple: {target!r}")

    packages = {}
    for target in targets:
        for package in linked_packages(metadata(target)):
            packages[package["id"]] = package
    if not packages:
        fail("cargo metadata resolved no linked packages")

    licences, stats = licences_page(packages.values(), targets)
    index = index_page(version_name, version_code)
    privacy = privacy_page()
    style = read_required(ABOUT / "style.css", "About stylesheet")

    out = args.out
    if out.exists() and not out.is_dir():
        fail(f"output asset root is not a directory: {out}")
    about = out / "about"
    about.mkdir(parents=True, exist_ok=True)
    (about / "index.html").write_text(index, encoding="utf-8")
    (about / "privacy.html").write_text(privacy, encoding="utf-8")
    (about / "licenses.html").write_text(licences, encoding="utf-8")
    (about / "style.css").write_text(style, encoding="utf-8")

    print(f"prepare-about: {stats['crates']} third-party crates, "
          f"{stats['unique']} distinct licence texts, targets {', '.join(targets)}")
    if stats["standard"]:
        print("prepare-about: standard texts used for " + "; ".join(stats["standard"]))
    print(f"prepare-about: wrote {about / 'index.html'}, privacy.html, licenses.html, style.css")


if __name__ == "__main__":
    main()
