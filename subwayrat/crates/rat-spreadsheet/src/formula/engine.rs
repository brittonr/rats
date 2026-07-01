//! Non-recursive expression evaluator.

const FIRST_INDEX: usize = 0;
const SINGLE_VALUE_COUNT: usize = 1;
const EVAL_FRAME_MULTIPLIER: usize = 3;
const MAX_EVAL_FRAMES: usize = 4096;
const MAX_EVAL_VALUES: usize = 4096;
const MAX_RANGE_CELLS: usize = 4096;

pub fn evaluate(expr: &super::ast::Expr, grid: &dyn super::Grid) -> crate::cell::CellValue {
    evaluate_with_registry(expr, grid, &super::registry::FunctionRegistry::default())
}

pub fn evaluate_with_registry(
    expr: &super::ast::Expr,
    grid: &dyn super::Grid,
    registry: &super::registry::FunctionRegistry,
) -> crate::cell::CellValue {
    match evaluate_result(expr, grid, registry) {
        Ok(value) => value,
        Err(error) => crate::cell::CellValue::Error(error),
    }
}

enum EvalFrame<'a> {
    Expr(&'a super::ast::Expr),
    Arg(&'a super::ast::Expr),
    Binary(&'a super::ast::Op),
    Function { name: &'a str, value_start: usize },
}

struct EvalContext<'a> {
    frames: Vec<EvalFrame<'a>>,
    values: Vec<crate::cell::CellValue>,
    frame_bound: usize,
    value_bound: usize,
}

impl<'a> EvalContext<'a> {
    fn new(value_bound: usize, frame_bound: usize) -> Self {
        Self {
            frames: Vec::with_capacity(frame_bound),
            values: Vec::with_capacity(value_bound),
            frame_bound,
            value_bound,
        }
    }

    fn push_frame(&mut self, frame: EvalFrame<'a>) -> Result<(), crate::cell::CellError> {
        if self.frames.len() >= self.frame_bound {
            return Err(crate::cell::CellError::ValueError);
        }
        self.frames.push(frame);
        Ok(())
    }

    fn push_value(&mut self, value: crate::cell::CellValue) -> Result<(), crate::cell::CellError> {
        if self.values.len() >= self.value_bound {
            return Err(crate::cell::CellError::ValueError);
        }
        self.values.push(value);
        Ok(())
    }

    fn pop_value(&mut self) -> Result<crate::cell::CellValue, crate::cell::CellError> {
        match self.values.pop() {
            Some(value) => Ok(value),
            None => Err(crate::cell::CellError::ValueError),
        }
    }
}

fn evaluate_result(
    expr: &super::ast::Expr,
    grid: &dyn super::Grid,
    registry: &super::registry::FunctionRegistry,
) -> Result<crate::cell::CellValue, crate::cell::CellError> {
    let value_bound = expr_value_bound(expr)?;
    let frame_bound = value_bound
        .saturating_mul(EVAL_FRAME_MULTIPLIER)
        .min(MAX_EVAL_FRAMES);
    debug_assert!(value_bound > FIRST_INDEX);
    debug_assert!(frame_bound >= value_bound);
    let mut context = EvalContext::new(value_bound, frame_bound);
    context.push_frame(EvalFrame::Expr(expr))?;

    while let Some(frame) = context.frames.pop() {
        match frame {
            EvalFrame::Expr(expr) => eval_expr_frame(expr, grid, &mut context)?,
            EvalFrame::Arg(expr) => eval_arg_frame(expr, grid, &mut context)?,
            EvalFrame::Binary(op) => eval_binary_frame(op, &mut context)?,
            EvalFrame::Function { name, value_start } => {
                let args = context.values.split_off(value_start);
                context.push_value(registry.call(name, &args))?;
            }
        }
    }

    if context.values.len() == SINGLE_VALUE_COUNT {
        context.pop_value()
    } else {
        Err(crate::cell::CellError::ValueError)
    }
}

fn eval_expr_frame<'a>(
    expr: &'a super::ast::Expr,
    grid: &dyn super::Grid,
    context: &mut EvalContext<'a>,
) -> Result<(), crate::cell::CellError> {
    match expr {
        super::ast::Expr::Number(n) => context.push_value(crate::cell::CellValue::Number(*n)),
        super::ast::Expr::CellRef(addr) => {
            context.push_value(super::span::resolve_cell_value(grid.get(*addr)))
        }
        super::ast::Expr::Range(_, _) => context.push_value(crate::cell::CellValue::Error(
            crate::cell::CellError::ValueError,
        )),
        super::ast::Expr::BinaryOp { op, left, right } => {
            context.push_frame(EvalFrame::Binary(op))?;
            context.push_frame(EvalFrame::Expr(right))?;
            context.push_frame(EvalFrame::Expr(left))
        }
        super::ast::Expr::FunctionCall { name, args } => {
            let value_start = context.values.len();
            context.push_frame(EvalFrame::Function {
                name: name.as_str(),
                value_start,
            })?;
            for arg in args.iter().rev() {
                context.push_frame(EvalFrame::Arg(arg))?;
            }
            Ok(())
        }
    }
}

fn eval_arg_frame<'a>(
    expr: &'a super::ast::Expr,
    grid: &dyn super::Grid,
    context: &mut EvalContext<'a>,
) -> Result<(), crate::cell::CellError> {
    match expr {
        super::ast::Expr::Range(start, end) => {
            collect_range_values_into(*start, *end, grid, context)
        }
        _ => context.push_frame(EvalFrame::Expr(expr)),
    }
}

fn eval_binary_frame(
    op: &super::ast::Op,
    context: &mut EvalContext<'_>,
) -> Result<(), crate::cell::CellError> {
    let right = context.pop_value()?;
    let left = context.pop_value()?;
    context.push_value(eval_binary_values(op, left, right))
}

fn eval_binary_values(
    op: &super::ast::Op,
    left: crate::cell::CellValue,
    right: crate::cell::CellValue,
) -> crate::cell::CellValue {
    match (&left, &right) {
        (crate::cell::CellValue::Number(l), crate::cell::CellValue::Number(r)) => {
            eval_number_binary(
                op,
                NumberOperands {
                    left: *l,
                    right: *r,
                },
            )
        }
        (crate::cell::CellValue::Error(e), _) => crate::cell::CellValue::Error(e.clone()),
        (_, crate::cell::CellValue::Error(e)) => crate::cell::CellValue::Error(e.clone()),
        _ => crate::cell::CellValue::Error(crate::cell::CellError::ValueError),
    }
}

#[derive(Debug, Clone, Copy)]
struct NumberOperands {
    left: f64,
    right: f64,
}

fn eval_number_binary(op: &super::ast::Op, operands: NumberOperands) -> crate::cell::CellValue {
    match op {
        super::ast::Op::Add => crate::cell::CellValue::Number(operands.left + operands.right),
        super::ast::Op::Sub => crate::cell::CellValue::Number(operands.left - operands.right),
        super::ast::Op::Mul => crate::cell::CellValue::Number(operands.left * operands.right),
        super::ast::Op::Div if operands.right == f64::default() => {
            crate::cell::CellValue::Error(crate::cell::CellError::DivByZero)
        }
        super::ast::Op::Div => crate::cell::CellValue::Number(operands.left / operands.right),
        super::ast::Op::Mod if operands.right == f64::default() => {
            crate::cell::CellValue::Error(crate::cell::CellError::DivByZero)
        }
        super::ast::Op::Mod => crate::cell::CellValue::Number(operands.left % operands.right),
        super::ast::Op::Gt => crate::cell::CellValue::Boolean(operands.left > operands.right),
        super::ast::Op::Lt => crate::cell::CellValue::Boolean(operands.left < operands.right),
        super::ast::Op::Gte => crate::cell::CellValue::Boolean(operands.left >= operands.right),
        super::ast::Op::Lte => crate::cell::CellValue::Boolean(operands.left <= operands.right),
        super::ast::Op::Eq => crate::cell::CellValue::Boolean(operands.left == operands.right),
        super::ast::Op::Neq => crate::cell::CellValue::Boolean(operands.left != operands.right),
    }
}

fn collect_range_values_into(
    start: crate::cell::CellAddr,
    end: crate::cell::CellAddr,
    grid: &dyn super::Grid,
    context: &mut EvalContext<'_>,
) -> Result<(), crate::cell::CellError> {
    let range = super::span::normalized_range(start, end);
    let range_bound = super::span::range_cell_count(range)?;
    if range_bound > MAX_RANGE_CELLS {
        return Err(crate::cell::CellError::ValueError);
    }

    for row in range.start_row..=range.end_row {
        for col in range.start_col..=range.end_col {
            let addr = crate::cell::CellAddr { col, row };
            context.push_value(super::span::resolve_cell_value(grid.get(addr)))?;
        }
    }
    Ok(())
}

struct ExprBound<'a> {
    count: usize,
    pending: Vec<&'a super::ast::Expr>,
}

impl<'a> ExprBound<'a> {
    fn new() -> Self {
        Self {
            count: FIRST_INDEX,
            pending: Vec::with_capacity(MAX_EVAL_FRAMES),
        }
    }

    fn push(&mut self, expr: &'a super::ast::Expr) -> Result<(), crate::cell::CellError> {
        if self.pending.len() >= MAX_EVAL_FRAMES {
            return Err(crate::cell::CellError::ValueError);
        }
        self.pending.push(expr);
        Ok(())
    }

    fn pop(&mut self) -> Option<&'a super::ast::Expr> {
        self.pending.pop()
    }

    fn add_value(&mut self) -> Result<(), crate::cell::CellError> {
        self.count = self.count.saturating_add(SINGLE_VALUE_COUNT);
        if self.count > MAX_EVAL_VALUES {
            return Err(crate::cell::CellError::ValueError);
        }
        Ok(())
    }
}

fn expr_value_bound(expr: &super::ast::Expr) -> Result<usize, crate::cell::CellError> {
    let mut bound = ExprBound::new();
    debug_assert!(bound.pending.capacity() >= SINGLE_VALUE_COUNT);
    debug_assert!(MAX_EVAL_VALUES <= MAX_EVAL_FRAMES);
    bound.push(expr)?;

    while let Some(expr) = bound.pop() {
        bound.add_value()?;
        match expr {
            super::ast::Expr::BinaryOp { left, right, .. } => {
                bound.push(right)?;
                bound.push(left)?;
            }
            super::ast::Expr::FunctionCall { args, .. } => {
                for arg in args {
                    bound.push(arg)?;
                }
            }
            super::ast::Expr::Range(start, end) => {
                bound.count = bound.count.saturating_add(super::span::range_cell_count(
                    super::span::normalized_range(*start, *end),
                )?);
            }
            super::ast::Expr::Number(_) | super::ast::Expr::CellRef(_) => {}
        }
    }

    Ok(bound.count.max(SINGLE_VALUE_COUNT))
}
