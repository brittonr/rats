//! Function registry and built-in spreadsheet functions.
//!
//! `SUM`, `AVG`, `MIN` and `MAX` compute a number from their arguments, so an error value in
//! those arguments is the result: ignoring it would report a total that contradicts the error
//! the user can see. `COUNT` reports how many cells hold a value, so it counts an error instead.

const BUILTIN_FUNCTION_COUNT: usize = 6;
const IF_ARG_COUNT: usize = 3;

type FunctionDef = Box<dyn Fn(&[crate::cell::CellValue]) -> crate::cell::CellValue>;

pub struct FunctionRegistry {
    functions: std::collections::HashMap<String, FunctionDef>,
}

impl Default for FunctionRegistry {
    fn default() -> Self {
        let mut registry = Self {
            functions: std::collections::HashMap::with_capacity(BUILTIN_FUNCTION_COUNT),
        };
        registry.register("SUM", sum_values);
        registry.register("AVG", average_values);
        registry.register("MIN", min_values);
        registry.register("MAX", max_values);
        registry.register("COUNT", count_values);
        registry.register("IF", if_value);
        registry
    }
}

impl FunctionRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register<F>(&mut self, name: &str, f: F)
    where
        F: Fn(&[crate::cell::CellValue]) -> crate::cell::CellValue + 'static,
    {
        self.functions.insert(name.to_uppercase(), Box::new(f));
    }

    pub(super) fn call(
        &self,
        name: &str,
        args: &[crate::cell::CellValue],
    ) -> crate::cell::CellValue {
        if let Some(func) = self.functions.get(&name.to_uppercase()) {
            func(args)
        } else {
            crate::cell::CellValue::Error(crate::cell::CellError::ValueError)
        }
    }
}

fn sum_values(args: &[crate::cell::CellValue]) -> crate::cell::CellValue {
    if let Some(error) = first_error(args) {
        return crate::cell::CellValue::Error(error);
    }
    let mut sum = f64::default();
    for arg in args {
        if let crate::cell::CellValue::Number(n) = arg {
            if !n.is_finite() {
                return crate::cell::CellValue::Error(crate::cell::CellError::ValueError);
            }
            sum += n;
        }
    }
    if !sum.is_finite() {
        return crate::cell::CellValue::Error(crate::cell::CellError::ValueError);
    }
    crate::cell::CellValue::Number(sum)
}

fn average_values(args: &[crate::cell::CellValue]) -> crate::cell::CellValue {
    if let Some(error) = first_error(args) {
        return crate::cell::CellValue::Error(error);
    }
    let mut sum = f64::default();
    let mut count = 0usize;
    for arg in args {
        if let crate::cell::CellValue::Number(n) = arg {
            if !n.is_finite() {
                return crate::cell::CellValue::Error(crate::cell::CellError::ValueError);
            }
            sum += n;
            count = count.saturating_add(1);
        }
    }
    debug_assert!(count <= args.len());
    if !sum.is_finite() {
        return crate::cell::CellValue::Error(crate::cell::CellError::ValueError);
    }
    debug_assert!(sum.is_finite());
    if count > 0 {
        crate::cell::CellValue::Number(sum / f64_from_usize(count))
    } else {
        // No numbers to average is the same division as 0/0, as spreadsheets report it.
        crate::cell::CellValue::Error(crate::cell::CellError::DivByZero)
    }
}

fn min_values(args: &[crate::cell::CellValue]) -> crate::cell::CellValue {
    if let Some(error) = first_error(args) {
        return crate::cell::CellValue::Error(error);
    }
    let mut min = f64::INFINITY;
    let mut has_number = false;
    for arg in args {
        if let crate::cell::CellValue::Number(n) = arg {
            if !n.is_finite() {
                return crate::cell::CellValue::Error(crate::cell::CellError::ValueError);
            }
            min = min.min(*n);
            has_number = true;
        }
    }
    debug_assert!(has_number || min == f64::INFINITY);
    debug_assert!(min.is_finite() || min.is_infinite());
    if has_number {
        crate::cell::CellValue::Number(min)
    } else {
        crate::cell::CellValue::Number(f64::default())
    }
}

fn max_values(args: &[crate::cell::CellValue]) -> crate::cell::CellValue {
    if let Some(error) = first_error(args) {
        return crate::cell::CellValue::Error(error);
    }
    let mut max = f64::NEG_INFINITY;
    let mut has_number = false;
    for arg in args {
        if let crate::cell::CellValue::Number(n) = arg {
            if !n.is_finite() {
                return crate::cell::CellValue::Error(crate::cell::CellError::ValueError);
            }
            max = max.max(*n);
            has_number = true;
        }
    }
    debug_assert!(has_number || max == f64::NEG_INFINITY);
    debug_assert!(max.is_finite() || max.is_infinite());
    if has_number {
        crate::cell::CellValue::Number(max)
    } else {
        crate::cell::CellValue::Number(f64::default())
    }
}

fn count_values(args: &[crate::cell::CellValue]) -> crate::cell::CellValue {
    let mut count = 0usize;
    for arg in args {
        if !matches!(arg, crate::cell::CellValue::Empty) {
            count = count.saturating_add(1);
        }
    }
    crate::cell::CellValue::Number(f64_from_usize(count))
}

fn if_value(args: &[crate::cell::CellValue]) -> crate::cell::CellValue {
    if args.len() != IF_ARG_COUNT {
        return crate::cell::CellValue::Error(crate::cell::CellError::ValueError);
    }

    let is_condition_true = match &args[0] {
        crate::cell::CellValue::Number(n) => *n != f64::default(),
        crate::cell::CellValue::Boolean(b) => *b,
        crate::cell::CellValue::Empty => false,
        _ => return crate::cell::CellValue::Error(crate::cell::CellError::ValueError),
    };

    if is_condition_true {
        args[1].clone()
    } else {
        args[2].clone()
    }
}

fn f64_from_usize(value: usize) -> f64 {
    match u32::try_from(value) {
        Ok(value_u32) => f64::from(value_u32),
        Err(_) => f64::from(u32::MAX),
    }
}

/// The first error value among `args`, in argument order.
fn first_error(args: &[crate::cell::CellValue]) -> Option<crate::cell::CellError> {
    args.iter().find_map(|arg| match arg {
        crate::cell::CellValue::Error(error) => Some(error.clone()),
        _ => None,
    })
}
