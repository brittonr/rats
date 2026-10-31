//! Dependency graph and non-recursive traversal.

const DEFAULT_DEPENDENTS_PER_CELL: usize = 2;
const MAX_DEPENDENCIES: usize = 4096;

pub struct DependencyGraph {
    /// Maps cell -> cells that depend on it.
    dependents: std::collections::HashMap<crate::cell::CellAddr, Vec<crate::cell::CellAddr>>,
}

impl Default for DependencyGraph {
    fn default() -> Self {
        Self::new()
    }
}

impl DependencyGraph {
    pub fn new() -> Self {
        Self {
            dependents: std::collections::HashMap::new(),
        }
    }

    /// Forget every cell `cell` was recorded as reading.
    ///
    /// Call this when `cell` stops holding a formula, so it neither triggers
    /// recalculation nor shows up as part of a cycle through stale links.
    pub fn clear_deps(&mut self, cell: crate::cell::CellAddr) {
        for deps in self.dependents.values_mut() {
            deps.retain(|&dep| dep != cell);
        }
    }

    pub fn update_deps(&mut self, cell: crate::cell::CellAddr, expr: &super::ast::Expr) {
        self.clear_deps(cell);

        if let Ok(dependencies) = extract_dependencies(expr) {
            for dep in dependencies {
                let deps = self
                    .dependents
                    .entry(dep)
                    .or_insert_with(|| Vec::with_capacity(DEFAULT_DEPENDENTS_PER_CELL));
                deps.push(cell);
            }
        }
    }

    pub fn get_dependents(&self, cell: crate::cell::CellAddr) -> Vec<crate::cell::CellAddr> {
        self.dependents.get(&cell).cloned().unwrap_or_default()
    }

    /// Cells to recalculate after `changed`, dependencies before dependents.
    pub fn get_recalc_order(
        &self,
        changed: crate::cell::CellAddr,
    ) -> Result<Vec<crate::cell::CellAddr>, crate::cell::CellError> {
        let mut traversal = RecalcTraversal::new(changed);
        traversal.push_visit(changed)?;

        while let Some(frame) = traversal.stack.pop() {
            if frame.is_exit {
                traversal.finish_cell(frame.cell);
                continue;
            }
            if traversal.visited.contains(&frame.cell) {
                continue;
            }
            if !traversal.visiting.insert(frame.cell) {
                return Err(crate::cell::CellError::CycleError);
            }
            traversal.push_exit(frame.cell)?;
            for dependent in self.get_dependents(frame.cell).into_iter().rev() {
                if traversal.visiting.contains(&dependent) {
                    return Err(crate::cell::CellError::CycleError);
                }
                if !traversal.visited.contains(&dependent) {
                    traversal.push_visit(dependent)?;
                }
            }
        }

        // The traversal finishes a cell only after everything that depends on
        // it, so the finish order lists dependents first. Reversing it puts
        // every cell after the cells it reads.
        let mut order = traversal.result;
        order.reverse();
        Ok(order)
    }
}

#[derive(Clone, Copy)]
struct RecalcFrame {
    cell: crate::cell::CellAddr,
    is_exit: bool,
}

struct RecalcTraversal {
    changed: crate::cell::CellAddr,
    stack: Vec<RecalcFrame>,
    visited: std::collections::HashSet<crate::cell::CellAddr>,
    visiting: std::collections::HashSet<crate::cell::CellAddr>,
    result: Vec<crate::cell::CellAddr>,
}

impl RecalcTraversal {
    fn new(changed: crate::cell::CellAddr) -> Self {
        Self {
            changed,
            stack: Vec::with_capacity(MAX_DEPENDENCIES),
            visited: std::collections::HashSet::with_capacity(MAX_DEPENDENCIES),
            visiting: std::collections::HashSet::with_capacity(MAX_DEPENDENCIES),
            result: Vec::with_capacity(MAX_DEPENDENCIES),
        }
    }

    fn push_visit(&mut self, cell: crate::cell::CellAddr) -> Result<(), crate::cell::CellError> {
        self.push_frame(RecalcFrame {
            cell,
            is_exit: false,
        })
    }

    fn push_exit(&mut self, cell: crate::cell::CellAddr) -> Result<(), crate::cell::CellError> {
        self.push_frame(RecalcFrame {
            cell,
            is_exit: true,
        })
    }

    fn push_frame(&mut self, frame: RecalcFrame) -> Result<(), crate::cell::CellError> {
        if self.stack.len() >= MAX_DEPENDENCIES {
            return Err(crate::cell::CellError::CycleError);
        }
        self.stack.push(frame);
        Ok(())
    }

    fn finish_cell(&mut self, cell: crate::cell::CellAddr) {
        self.visiting.remove(&cell);
        self.visited.insert(cell);
        if cell != self.changed {
            self.result.push(cell);
        }
    }
}

fn extract_dependencies(
    expr: &super::ast::Expr,
) -> Result<Vec<crate::cell::CellAddr>, crate::cell::CellError> {
    let mut traversal = DependencyTraversal::new();
    debug_assert!(traversal.pending.capacity() >= DEFAULT_DEPENDENTS_PER_CELL);
    debug_assert!(traversal.deps.capacity() >= DEFAULT_DEPENDENTS_PER_CELL);
    traversal.push_expr(expr)?;

    while let Some(expr) = traversal.pending.pop() {
        match expr {
            super::ast::Expr::CellRef(addr) => traversal.push_dep(*addr),
            super::ast::Expr::Range(start, end) => traversal.push_range(*start, *end),
            super::ast::Expr::BinaryOp { left, right, .. } => {
                traversal.push_expr(right)?;
                traversal.push_expr(left)?;
            }
            super::ast::Expr::FunctionCall { args, .. } => {
                for arg in args {
                    traversal.push_expr(arg)?;
                }
            }
            super::ast::Expr::Number(_) => {}
        }
    }

    Ok(traversal.deps)
}

struct DependencyTraversal<'a> {
    pending: Vec<&'a super::ast::Expr>,
    deps: Vec<crate::cell::CellAddr>,
}

impl<'a> DependencyTraversal<'a> {
    fn new() -> Self {
        Self {
            pending: Vec::with_capacity(MAX_DEPENDENCIES),
            deps: Vec::with_capacity(MAX_DEPENDENCIES),
        }
    }

    fn push_expr(&mut self, expr: &'a super::ast::Expr) -> Result<(), crate::cell::CellError> {
        if self.pending.len() >= MAX_DEPENDENCIES {
            return Err(crate::cell::CellError::ValueError);
        }
        self.pending.push(expr);
        Ok(())
    }

    fn push_dep(&mut self, addr: crate::cell::CellAddr) {
        if self.deps.len() < MAX_DEPENDENCIES {
            self.deps.push(addr);
        }
    }

    fn push_range(&mut self, start: crate::cell::CellAddr, end: crate::cell::CellAddr) {
        let start_col = start.column().host().min(end.column().host());
        let end_col = start.column().host().max(end.column().host());
        let start_row = start.row().host().min(end.row().host());
        let end_row = start.row().host().max(end.row().host());

        // `push_dep` stops recording at the cap, so stop walking there too: a
        // range like B1:ZZZZZZ999999 must not be iterated cell by cell.
        let remaining = MAX_DEPENDENCIES.saturating_sub(self.deps.len());
        let cells =
            (start_row..=end_row).flat_map(|row| (start_col..=end_col).map(move |col| (col, row)));
        for (col, row) in cells.take(remaining) {
            self.push_dep(crate::cell::CellAddr::from_host(col, row));
        }
    }
}
