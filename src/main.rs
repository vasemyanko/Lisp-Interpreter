use std::fs;
use std::io::{self, Write};

#[derive(Debug, PartialEq, Clone)]
enum SExpression {
    Atom(String),
    String(String),
    Pair(Box<SExpression>, Box<SExpression>),
    Empty,

    Closure {
        parameters: Box<SExpression>,
        body: Box<SExpression>,
        environment: Box<SExpression>,
    },
}

type Environment = Vec<(String, SExpression)>;

fn car(expression: &SExpression) -> Option<&SExpression> {
    match expression {
        SExpression::Pair(first, _) => Some(first),
        _ => None,
    }
}

fn cdr(expression: &SExpression) -> Option<&SExpression> {
    match expression {
        SExpression::Pair(_, rest) => Some(rest),
        _ => None,
    }
}

fn cons(first: SExpression, rest: SExpression) -> SExpression {
    SExpression::Pair(Box::new(first), Box::new(rest))
}

fn lookup(
    name: &str,
    rho: &Environment,
    local_stack: &SExpression,
) -> SExpression {
    let mut stack = local_stack;

    while let SExpression::Pair(local_env, rest) = stack {

        if let SExpression::Pair(names, values) = local_env.as_ref() {
            let mut name_list = names.as_ref();
            let mut value_list = values.as_ref();

            loop {
                match (name_list, value_list) {
                    (
                        SExpression::Pair(current_name, remaining_names),
                        SExpression::Pair(current_value, remaining_values),
                    ) => {
                        if let SExpression::Atom(symbol) = current_name.as_ref() {
                            if symbol == name {
                                return current_value.as_ref().clone();
                            }
                        }

                        name_list = remaining_names.as_ref();
                        value_list = remaining_values.as_ref();
                    }
                    _ => break,
                }
            }
        }

        stack = rest.as_ref();
    }

    for (symbol, value) in rho {
        if symbol == name {
            return value.clone();
        }
    }

    SExpression::Atom(name.to_string())
}

fn is_nil(expression: &SExpression) -> SExpression {
    match expression {
        SExpression::Empty => SExpression::Atom("T".to_string()),
        _ => SExpression::Empty,
    }
}

fn is_atom(expression: &SExpression) -> SExpression {
    match expression {
        SExpression::Atom(_) => SExpression::Atom("T".to_string()),
        _ => SExpression::Empty,
    }
}

fn is_list(expression: &SExpression) -> SExpression {
    let mut current = expression;

    loop {
        match current {
            SExpression::Empty => {
                return SExpression::Atom("T".to_string());
            }
            SExpression::Pair(_, rest) => {
                current = rest;
            }
            SExpression::Atom(_)
            | SExpression::String(_)
            | SExpression::Closure { .. } => {
                return SExpression::Empty;
            }
        }
    }
}

fn is_string(expression: &SExpression) -> SExpression {
    match expression {
        SExpression::String(_) => {
            SExpression::Atom("T".to_string())
        }
        _ => SExpression::Empty,
    }
}

fn is_equal(first: &SExpression, second: &SExpression) -> SExpression {
    match (first, second) {
        (SExpression::Atom(a), SExpression::Atom(b)) if a == b => {
            SExpression::Atom("T".to_string())
        }

        (SExpression::String(a), SExpression::String(b)) if a == b => {
            SExpression::Atom("T".to_string())
        }

        _ => SExpression::Empty,
    }
}

fn is_structurally_equal(
    first: &SExpression,
    second: &SExpression,
) -> SExpression {
    if first == second {
        SExpression::Atom("T".to_string())
    } else {
        SExpression::Empty
    }
}

fn get_number(expression: &SExpression) -> Result<i64, String> {
    match expression {
        SExpression::Atom(value) => value
            .parse::<i64>()
            .map_err(|_| format!("Expected a number, got '{value}'")),
        _ => Err("Expected a number".to_string()),
    }
}

fn concat_strings(arguments: &SExpression) -> Result<SExpression, String> {
    let mut result = String::new();
    let mut current = arguments;

    loop {
        match current {
            SExpression::Empty => {
                return Ok(SExpression::String(result));
            }

            SExpression::Pair(first, rest) => {
                match first.as_ref() {
                    SExpression::String(value) => {
                        result.push_str(value);
                    }

                    _ => {
                        return Err(
                            "concat expects string arguments".to_string()
                        );
                    }
                }

                current = rest;
            }

            _ => {
                return Err(
                    "concat expects a list of arguments".to_string()
                );
            }
        }
    }
}

fn string_length(expression: &SExpression) -> Result<SExpression, String> {
    match expression {
        SExpression::String(value) => {
            let length = value.chars().count();

            Ok(SExpression::Atom(length.to_string()))
        }

        _ => Err("length expects a string".to_string()),
    }
}

fn substring(
    expression: &SExpression,
    start: &SExpression,
    end: &SExpression,
) -> Result<SExpression, String> {
    let value = match expression {
        SExpression::String(value) => value,
        _ => return Err("substring expects a string".to_string()),
    };

    let start = match start {
        SExpression::Atom(value) => value.parse::<usize>()
            .map_err(|_| "Invalid start index".to_string())?,
        _ => return Err("Invalid start index".to_string()),
    };

    let end = match end {
        SExpression::Atom(value) => value.parse::<usize>()
            .map_err(|_| "Invalid end index".to_string())?,
        _ => return Err("Invalid end index".to_string()),
    };

    let length = value.chars().count();

    if start > end || end > length {
        return Err("Substring indices out of bounds".to_string());
    }

    let result: String = value
        .chars()
        .skip(start)
        .take(end - start)
        .collect();

    Ok(SExpression::String(result))
}

fn apply_function(
    function: &SExpression,
    arguments: &SExpression,
    rho: &mut Environment,
    local_stack: &mut SExpression,
) -> Result<SExpression, String> {
    if is_macro(function) {
        let expansion = expand_macro(
            function,
            arguments,
            rho,
            local_stack
        )?;

        return eval(
            &expansion,
            rho,
            local_stack
        );
    }

    let actuals = eval_arguments(
        arguments,
        rho,
        local_stack
    )?;

    apply_function_values(
        function,
        &actuals,
        rho,
        local_stack
    )
}

fn apply_function_values(
    function: &SExpression,
    actuals: &SExpression,
    rho: &mut Environment,
    local_stack: &mut SExpression,
) -> Result<SExpression, String> {
    match function {
        SExpression::Closure {
            parameters,
            body,
            environment,
        } => {
            let saved_stack = local_stack.clone();

            let local_env = cons(
                parameters.as_ref().clone(),
                actuals.clone()
            );

            *local_stack = cons(
                local_env,
                environment.as_ref().clone()
            );

            let result = eval(body, rho, local_stack);

            *local_stack = saved_stack;

            result
        }

        SExpression::Pair(head, function_parts) => {
            if !matches!(
                head.as_ref(),
                SExpression::Atom(name) if name == "function"
            ) {
                return Err("Not a function".to_string());
            }

            let (parameters, body) =
                get_two_arguments(function_parts)?;

            let local_env = cons(
                parameters.clone(),
                actuals.clone()
            );

            *local_stack = cons(
                local_env,
                local_stack.clone()
            );

            let result = eval(body, rho, local_stack);

            *local_stack = cdr(local_stack)
                .cloned()
                .unwrap_or(SExpression::Empty);

            result
        }

        _ => Err("Not a function".to_string()),
    }
}

fn is_macro(expression: &SExpression) -> bool {
    match expression {
        SExpression::Pair(head, _) => {
            matches!(
                head.as_ref(),
                SExpression::Atom(name) if name == "macro"
            )
        }

        _ => false,
    }
}

fn expand_macro(
    macro_expression: &SExpression,
    arguments: &SExpression,
    rho: &mut Environment,
    local_stack: &mut SExpression,
) -> Result<SExpression, String> {
    match macro_expression {
        SExpression::Pair(head, macro_parts) => {
            if !matches!(
                head.as_ref(),
                SExpression::Atom(name) if name == "macro"
            ) {
                return Err("Not a macro".to_string());
            }

            let (parameters, body) =
                get_two_arguments(macro_parts)?;

                validate_macro_arguments(
                    parameters,
                    arguments
                )?;

            let saved_stack = local_stack.clone();

            let local_env = cons(
                parameters.clone(),
                arguments.clone()
            );

            *local_stack = cons(
                local_env,
                local_stack.clone()
            );

            let expansion = eval(
                body,
                rho,
                local_stack
            );

            *local_stack = saved_stack;

            expansion
        }

        _ => Err("Not a macro".to_string()),
    }
}

fn macroexpand_once(
    expression: &SExpression,
    rho: &mut Environment,
    local_stack: &mut SExpression,
) -> Result<SExpression, String> {
    match expression {
        SExpression::Pair(operator, arguments) => {
            if let SExpression::Atom(name) =
                operator.as_ref()
            {
                let function = lookup(
                    name,
                    rho,
                    local_stack
                );

                if is_macro(&function) {
                    return expand_macro(
                        &function,
                        arguments,
                        rho,
                        local_stack
                    );
                }
            }

            Ok(expression.clone())
        }

        _ => Ok(expression.clone()),
    }
}

fn validate_macro_arguments(
    parameters: &SExpression,
    arguments: &SExpression,
) -> Result<(), String> {
    match (parameters, arguments) {
        (SExpression::Empty, SExpression::Empty) => {
            Ok(())
        }

        (
            SExpression::Pair(parameter, remaining_parameters),
            SExpression::Pair(_, remaining_arguments),
        ) => {
            if !matches!(
                parameter.as_ref(),
                SExpression::Atom(_)
            ) {
                return Err(
                    "Macro parameter must be a symbol".to_string()
                );
            }

            validate_macro_arguments(
                remaining_parameters,
                remaining_arguments
            )
        }

        (SExpression::Empty, _) => {
            Err("Too many macro arguments".to_string())
        }

        (SExpression::Pair(_, _), SExpression::Empty) => {
            Err("Too few macro arguments".to_string())
        }

        _ => Err(
            "Invalid macro parameter or argument list".to_string()
        ),
    }
}

fn map_list(
    function: &SExpression,
    list: &SExpression,
    rho: &mut Environment,
    local_stack: &mut SExpression,
) -> Result<SExpression, String> {
    match list {
        SExpression::Empty => {
            Ok(SExpression::Empty)
        }

        SExpression::Pair(first, rest) => {
            let arguments = build_list(
                vec![first.as_ref().clone()]
            );

            let value = apply_function_values(
                function,
                &arguments,
                rho,
                local_stack
            )?;

            let remaining = map_list(
                function,
                rest,
                rho,
                local_stack
            )?;

            Ok(cons(value, remaining))
        }

        _ => Err(
            "map expects a proper list".to_string()
        ),
    }
}

fn filter_list(
    function: &SExpression,
    list: &SExpression,
    rho: &mut Environment,
    local_stack: &mut SExpression,
) -> Result<SExpression, String> {
    match list {
        SExpression::Empty => {
            Ok(SExpression::Empty)
        }

        SExpression::Pair(first, rest) => {
            let arguments = build_list(
                vec![first.as_ref().clone()]
            );

            let predicate = apply_function_values(
                function,
                &arguments,
                rho,
                local_stack
            )?;

            let remaining = filter_list(
                function,
                rest,
                rho,
                local_stack
            )?;

            if matches!(predicate, SExpression::Empty) {
                Ok(remaining)
            } else {
                Ok(cons(
                    first.as_ref().clone(),
                    remaining
                ))
            }
        }

        _ => Err(
            "filter expects a proper list".to_string()
        ),
    }
}

fn reduce_list(
    function: &SExpression,
    accumulator: SExpression,
    list: &SExpression,
    rho: &mut Environment,
    local_stack: &mut SExpression,
) -> Result<SExpression, String> {
    match list {
        SExpression::Empty => {
            Ok(accumulator)
        }

        SExpression::Pair(first, rest) => {
            let arguments = build_list(vec![
                accumulator,
                first.as_ref().clone(),
            ]);

            let value = apply_function_values(
                function,
                &arguments,
                rho,
                local_stack
            )?;

            reduce_list(
                function,
                value,
                rest,
                rho,
                local_stack
            )
        }

        _ => Err(
            "reduce expects a proper list".to_string()
        ),
    }
}

fn eval_arguments(
    arguments: &SExpression,
    rho: &mut Environment,
    local_stack: &mut SExpression,
) -> Result<SExpression, String> {
    match arguments {
        SExpression::Empty => Ok(SExpression::Empty),

        SExpression::Pair(first, rest) => {
            let value = eval(first, rho, local_stack)?;
            let remaining = eval_arguments(rest, rho, local_stack)?;
            Ok(cons(value, remaining))
        }

        _ => Err("Arguments must form a list".to_string()),
    }
}

fn eval_bindings(
    bindings: &SExpression,
    rho: &mut Environment,
    local_stack: &mut SExpression,
) -> Result<(SExpression, SExpression), String> {
    let mut names = Vec::new();
    let mut values = Vec::new();
    let mut current = bindings;

    loop {
        match current {
            SExpression::Empty => break,

            SExpression::Pair(binding, rest) => {
                let (name, expression) =
                    get_two_arguments(binding)?;

                match name {
                    SExpression::Atom(_) => {
                        names.push(name.clone());
                    }

                    _ => {
                        return Err(
                            "let binding name must be an atom"
                                .to_string()
                        );
                    }
                }

                let value = eval(
                    expression,
                    rho,
                    local_stack
                )?;

                values.push(value);
                current = rest;
            }

            _ => {
                return Err(
                    "let bindings must form a list".to_string()
                );
            }
        }
    }

    Ok((build_list(names), build_list(values)))
}

fn eval_let_star(
    bindings: &SExpression,
    body: &SExpression,
    rho: &mut Environment,
    local_stack: &mut SExpression,
) -> Result<SExpression, String> {
    match bindings {
        SExpression::Empty => {
            eval(body, rho, local_stack)
        }

        SExpression::Pair(binding, rest) => {
            let (name, expression) =
                get_two_arguments(binding)?;

            if !matches!(name, SExpression::Atom(_)) {
                return Err(
                    "let* binding name must be an atom"
                        .to_string()
                );
            }

            let value = eval(expression, rho, local_stack)?;

            let names = build_list(vec![name.clone()]);
            let values = build_list(vec![value]);

            let local_env = cons(names, values);

            *local_stack = cons(
                local_env,
                local_stack.clone()
            );

            let result = eval_let_star(
                rest,
                body,
                rho,
                local_stack
            );

            *local_stack = cdr(local_stack)
                .cloned()
                .unwrap_or(SExpression::Empty);

            result
        }

        _ => Err(
            "let* bindings must form a list".to_string()
        ),
    }
}

fn eval_file(
    filename: &str,
    rho: &mut Environment,
    local_stack: &mut SExpression,
) -> Result<SExpression, String> {
    let contents = fs::read_to_string(filename)
        .map_err(|error| format!("Cannot load {filename}: {error}"))?;

    let tokens = tokenize(&contents)?;
    let mut position = 0;
    let mut result = SExpression::Empty;

    while position < tokens.len() {
        let expression = parse_expression(&tokens, &mut position)?;

        result = eval(&expression, rho, local_stack)?;
    }

    Ok(result)
}

fn eval(
    expression: &SExpression,
    rho: &mut Environment,
    local_stack: &mut SExpression,
) -> Result<SExpression, String> {
    match expression {
        SExpression::Atom(name) => Ok(lookup(name, rho, local_stack)),

        SExpression::String(value) => {
            Ok(SExpression::String(value.clone()))
        }

        SExpression::Empty => Ok(SExpression::Empty),

        SExpression::Closure { .. } => {
            Ok(expression.clone())
        }

        SExpression::Pair(operator, arguments) => {
            let function_name = match operator.as_ref() {
                SExpression::Atom(name) => name.as_str(),

                _ => {
                    let function = eval(
                        operator,
                        rho,
                        local_stack
                    )?;

                    return apply_function(
                        &function,
                        arguments,
                        rho,
                        local_stack
                    );
                }
            };

            match function_name {
                "quote" => {
                    let argument = get_one_argument(arguments)?;
                    Ok(argument.clone())
                }

                "car" => {
                    let argument = get_one_argument(arguments)?;
                    let value = eval(argument, rho, local_stack)?;
                    car(&value)
                        .cloned()
                        .ok_or_else(|| "car expects a pair".to_string())
                }

                "cdr" => {
                    let argument = get_one_argument(arguments)?;
                    let value = eval(argument, rho, local_stack)?;
                    cdr(&value)
                        .cloned()
                        .ok_or_else(|| "cdr expects a pair".to_string())
                }

                "cons" => {
                    let (first_arg, second_arg) =
                        get_two_arguments(arguments)?;
                    let first = eval(first_arg, rho, local_stack)?;
                    let second = eval(second_arg, rho, local_stack)?;
                    Ok(cons(first, second))
                }

                "list" => {
                    eval_arguments(arguments, rho, local_stack)
                }

                "map" => {
                    let (function_expr, list_expr) =
                        get_two_arguments(arguments)?;

                    let function = eval(
                        function_expr,
                        rho,
                        local_stack
                    )?;

                    let list = eval(
                        list_expr,
                        rho,
                        local_stack
                    )?;

                    map_list(
                        &function,
                        &list,
                        rho,
                        local_stack
                    )
                }

                "filter" => {
                    let (function_expr, list_expr) =
                        get_two_arguments(arguments)?;

                    let function = eval(
                        function_expr,
                        rho,
                        local_stack
                    )?;

                    let list = eval(
                        list_expr,
                        rho,
                        local_stack
                    )?;

                    filter_list(
                        &function,
                        &list,
                        rho,
                        local_stack
                    )
                }

                "reduce" => {
                    let (function_expr, initial_expr, list_expr) =
                        get_three_arguments(arguments)?;

                    let function = eval(
                        function_expr,
                        rho,
                        local_stack
                    )?;

                    let initial = eval(
                        initial_expr,
                        rho,
                        local_stack
                    )?;

                    let list = eval(
                        list_expr,
                        rho,
                        local_stack
                    )?;

                    reduce_list(
                        &function,
                        initial,
                        &list,
                        rho,
                        local_stack
                    )
                }

                "print" => {
                    let argument = get_one_argument(arguments)?;
                    let value = eval(argument, rho, local_stack)?;

                    println!("{}", print_expression(&value));

                    Ok(value)
                }

                "load" => {
                    let argument = get_one_argument(arguments)?;
                    let value = eval(argument, rho, local_stack)?;

                    match value {
                        SExpression::Atom(filename) |
                        SExpression::String(filename) => {
                            eval_file(&filename, rho, local_stack)
                        }

                        _ => Err("load expects a filename".to_string()),
                    }
                }

                "eval" => {
                    let argument = get_one_argument(arguments)?;
                    let value = eval(argument, rho, local_stack)?;
                    eval(&value, rho, local_stack)
                }

                "set" => {
                    let (name_expr, value_expr) =
                        get_two_arguments(arguments)?;

                    let name = match name_expr {
                        SExpression::Atom(name) => name.clone(),
                        _ => return Err(
                            "set expects a symbol as its first argument".to_string()
                        ),
                    };

                    let value = eval(value_expr, rho, local_stack)?;
                    rho.insert(0, (name, value.clone()));

                    Ok(value)
                }

                "nil?" => {
                    let argument = get_one_argument(arguments)?;
                    let value = eval(argument, rho, local_stack)?;
                    Ok(is_nil(&value))
                }

                "atom?" => {
                    let argument = get_one_argument(arguments)?;
                    let value = eval(argument, rho, local_stack)?;
                    Ok(is_atom(&value))
                }

                "list?" => {
                    let argument = get_one_argument(arguments)?;
                    let value = eval(argument, rho, local_stack)?;
                    Ok(is_list(&value))
                }

                "string?" => {
                    let argument = get_one_argument(arguments)?;
                    let value = eval(argument, rho, local_stack)?;

                    Ok(is_string(&value))
                }

                "concat" => {
                    let values = eval_arguments(arguments, rho, local_stack)?;

                    concat_strings(&values)
                }

                "length" => {
                    let argument = get_one_argument(arguments)?;
                    let value = eval(argument, rho, local_stack)?;

                    string_length(&value)
                }

                "substring" => {
                    let (string, start, end) = get_three_arguments(arguments)?;

                    let string = eval(string, rho, local_stack)?;
                    let start = eval(start, rho, local_stack)?;
                    let end = eval(end, rho, local_stack)?;

                    substring(&string, &start, &end)
                }

                "and?" => {
                    let (first_arg, second_arg) = get_two_arguments(arguments)?;

                    let first = eval(first_arg, rho, local_stack)?;

                    if is_nil(&first) == SExpression::Atom("T".to_string()) {
                        Ok(SExpression::Empty)
                    } else {
                        let second = eval(second_arg, rho, local_stack)?;

                        if is_nil(&second) == SExpression::Atom("T".to_string()) {
                            Ok(SExpression::Empty)
                        } else {
                            Ok(SExpression::Atom("T".to_string()))
                        }
                    }
                }

                "or?" => {
                    let (first_arg, second_arg) = get_two_arguments(arguments)?;

                    let first = eval(first_arg, rho, local_stack)?;

                    if is_nil(&first) != SExpression::Atom("T".to_string()) {
                        Ok(SExpression::Atom("T".to_string()))
                    } else {
                        let second = eval(second_arg, rho, local_stack)?;

                        if is_nil(&second) != SExpression::Atom("T".to_string()) {
                            Ok(SExpression::Atom("T".to_string()))
                        } else {
                            Ok(SExpression::Empty)
                        }
                    }
                }

                "eq?" => {
                    let (first_arg, second_arg) = get_two_arguments(arguments)?;

                    let first = eval(first_arg, rho, local_stack)?;
                    let second = eval(second_arg, rho, local_stack)?;

                    Ok(is_equal(&first, &second))
                }

                "equal?" => {
                    let (first, second) = get_two_arguments(arguments)?;

                    let first = eval(first, rho, local_stack)?;
                    let second = eval(second, rho, local_stack)?;

                    Ok(is_structurally_equal(&first, &second))
                }

                "if" => {
                    let (condition, remaining) = match &**arguments {
                        SExpression::Pair(condition, remaining) => {
                            (condition.as_ref(), remaining.as_ref())
                        }
                        _ => return Err("if expects three arguments".to_string()),
                    };

                    let (then_expression, else_arguments) = match remaining {
                        SExpression::Pair(then_expression, else_arguments) => {
                            (then_expression.as_ref(), else_arguments.as_ref())
                        }
                        _ => return Err("if expects three arguments".to_string()),
                    };

                    let else_expression = get_one_argument(else_arguments)?;

                    let condition_value = eval(condition, rho, local_stack)?;

                   if condition_value == SExpression::Empty {
                        eval(else_expression, rho, local_stack)
                    } else {
                        eval(then_expression, rho, local_stack)
                    }
                }

                "cond" => {
                    let clauses = get_one_argument(arguments)?;
                    let mut remaining = clauses;

                    loop {
                        match remaining {
                            SExpression::Pair(condition, rest) => {
                                let rest = rest.as_ref();

                                let (result_expression, next) = match rest {
                                    SExpression::Pair(result_expression, next) => {
                                        (result_expression.as_ref(), next.as_ref())
                                    }
                                    _ => return Err("cond expects condition/result pairs".to_string()),
                                };

                                let condition_value = eval(condition, rho, local_stack)?;

                                if condition_value != SExpression::Empty {
                                    return eval(result_expression, rho, local_stack);
                                }

                                remaining = next;
                            }
                            SExpression::Empty => {
                                return Ok(SExpression::Empty);
                            }
                            _ => return Err("cond expects a list of condition/result pairs".to_string()),
                        }
                    }
                }

                "add" => {
                    let (first_arg, second_arg) = get_two_arguments(arguments)?;

                    let first = eval(first_arg, rho, local_stack)?;
                    let second = eval(second_arg, rho, local_stack)?;

                    let a = get_number(&first)?;
                    let b = get_number(&second)?;

                    Ok(SExpression::Atom((a + b).to_string()))
                }

                "sub" => {
                    let (first_arg, second_arg) = get_two_arguments(arguments)?;

                    let first = eval(first_arg, rho, local_stack)?;
                    let second = eval(second_arg, rho, local_stack)?;

                    let a = get_number(&first)?;
                    let b = get_number(&second)?;

                    Ok(SExpression::Atom((a - b).to_string()))
                }

                "mul" => {
                    let (first_arg, second_arg) = get_two_arguments(arguments)?;

                    let first = eval(first_arg, rho, local_stack)?;
                    let second = eval(second_arg, rho, local_stack)?;

                    let a = get_number(&first)?;
                    let b = get_number(&second)?;

                    Ok(SExpression::Atom((a * b).to_string()))
                }

                "div" => {
                    let (first_arg, second_arg) = get_two_arguments(arguments)?;

                    let first = eval(first_arg, rho, local_stack)?;
                    let second = eval(second_arg, rho, local_stack)?;

                    let a = get_number(&first)?;
                    let b = get_number(&second)?;

                    if b == 0 {
                        return Err("Division by zero".to_string());
                    }

                    Ok(SExpression::Atom((a / b).to_string()))
                }

                "rem" => {
                    let (first_arg, second_arg) = get_two_arguments(arguments)?;

                    let first = eval(first_arg, rho, local_stack)?;
                    let second = eval(second_arg, rho, local_stack)?;

                    let a = get_number(&first)?;
                    let b = get_number(&second)?;

                    if b == 0 {
                        return Err("Division by zero".to_string());
                    }

                    Ok(SExpression::Atom((a % b).to_string()))
                }

                "lt" => {
                    let (first_arg, second_arg) = get_two_arguments(arguments)?;

                    let first = eval(first_arg, rho, local_stack)?;
                    let second = eval(second_arg, rho, local_stack)?;

                    let a = get_number(&first)?;
                    let b = get_number(&second)?;

                    if a < b {
                        Ok(SExpression::Atom("T".to_string()))
                    } else {
                        Ok(SExpression::Empty)
                    }
                }

                "def" => {
                    let (name_expr, remaining) = match arguments.as_ref() {
                        SExpression::Pair(name, rest) => (name.as_ref(), rest.as_ref()),
                        _ => return Err("def expects three arguments".to_string()),
                    };

                    let (parameters, remaining) = match remaining {
                        SExpression::Pair(parameters, rest) => {
                            (parameters.as_ref(), rest.as_ref())
                        }
                        _ => return Err("def expects three arguments".to_string()),
                    };

                    let body = get_one_argument(remaining)?;

                    let name = match name_expr {
                        SExpression::Atom(name) => name.clone(),
                        _ => return Err("def expects a function name".to_string()),
                    };

                    let function_expression = build_list(vec![
                        SExpression::Atom("function".to_string()),
                        parameters.clone(),
                        body.clone(),
                    ]);

                    let set_expression = build_list(vec![
                        SExpression::Atom("set".to_string()),
                        SExpression::Atom(name),
                        function_expression,
                    ]);

                    eval(&set_expression, rho, local_stack)
                }

                "defmacro" => {
                    let (name, parameters, body) =
                        get_three_arguments(arguments)?;

                    let macro_expression = build_list(vec![
                        SExpression::Atom("macro".to_string()),
                        parameters.clone(),
                        body.clone(),
                    ]);

                    let set_expression = build_list(vec![
                        SExpression::Atom("set".to_string()),
                        name.clone(),
                        macro_expression,
                    ]);

                    eval(&set_expression, rho, local_stack)
                }

                "function" => {
                    get_two_arguments(arguments)?;
                    Ok(expression.clone())
                }

                "macro" => {
                    get_two_arguments(arguments)?;

                    Ok(expression.clone())
                }

                "macroexpand" => {
                    let argument = get_one_argument(arguments)?;

                    let value = eval(
                        argument,
                        rho,
                        local_stack
                    )?;

                    macroexpand_once(
                        &value,
                        rho,
                        local_stack
                    )
                }

                "lambda" => {
                    let (parameters, body) = get_two_arguments(arguments)?;

                    Ok(SExpression::Closure {
                        parameters: Box::new(parameters.clone()),
                        body: Box::new(body.clone()),
                        environment: Box::new(local_stack.clone()),
                    })
                }

                "let" => {
                    let (bindings, body) = get_two_arguments(arguments)?;

                    let (names, values) = eval_bindings(
                        bindings,
                        rho,
                        local_stack
                    )?;

                    let local_env = cons(names, values);

                    *local_stack = cons(local_env, local_stack.clone());

                    let result = eval(body, rho, local_stack);

                    *local_stack = cdr(local_stack)
                        .cloned()
                        .unwrap_or(SExpression::Empty);

                    result
                }

                "let*" => {
                    let (bindings, body) = get_two_arguments(arguments)?;

                    eval_let_star(bindings, body, rho, local_stack)
                }

                _ => {
                    let function = lookup(
                        function_name,
                        rho,
                        local_stack
                    );

                    apply_function(
                        &function,
                        arguments,
                        rho,
                        local_stack
                    )
                }
            }
        }
    }
}


fn get_one_argument(
    arguments: &SExpression,
) -> Result<&SExpression, String> {
    match arguments {
        SExpression::Pair(argument, rest) => {
            if matches!(rest.as_ref(), SExpression::Empty) {
                Ok(argument)
            } else {
                Err("Expected exactly one argument".to_string())
            }
        }
        _ => Err("Expected one argument".to_string()),
    }
}

fn get_two_arguments(
    arguments: &SExpression,
) -> Result<(&SExpression, &SExpression), String> {
    match arguments {
        SExpression::Pair(first, rest) => match rest.as_ref() {
            SExpression::Pair(second, remaining) => {
                if matches!(remaining.as_ref(), SExpression::Empty) {
                    Ok((first, second))
                } else {
                    Err("Expected exactly two arguments".to_string())
                }
            }
            _ => Err("Expected two arguments".to_string()),
        },
        _ => Err("Expected two arguments".to_string()),
    }
}

fn get_three_arguments(
    arguments: &SExpression,
) -> Result<(&SExpression, &SExpression, &SExpression), String> {
    if let SExpression::Pair(first, rest) = arguments {
        if let SExpression::Pair(second, rest) = rest.as_ref() {
            if let SExpression::Pair(third, rest) = rest.as_ref() {
                if matches!(rest.as_ref(), SExpression::Empty) {
                    return Ok((first, second, third));
                }
            }
        }
    }

    Err("Expected exactly three arguments".to_string())
}


#[derive(Debug, PartialEq)]
enum Token {
    LeftParen,
    RightParen,
    Quote,
    Symbol(String),
    String(String),
}


fn tokenize(input: &str) -> Result<Vec<Token>, String> {
    let mut tokens = Vec::new();
    let mut current_symbol = String::new();
    let mut in_comment = false;
    let mut in_string = false;
    let mut current_string = String::new();
    let mut escaped = false;

    for ch in input.chars() {

        if in_string {
            if escaped {
                match ch {
                    'n' => current_string.push('\n'),
                    't' => current_string.push('\t'),
                    'r' => current_string.push('\r'),
                    '"' => current_string.push('"'),
                    '\\' => current_string.push('\\'),
                    _ => {
                        current_string.push('\\');
                        current_string.push(ch);
                    }
                }

                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                tokens.push(Token::String(
                    std::mem::take(&mut current_string)
                ));

                in_string = false;
            } else {
                current_string.push(ch);
            }

            continue;
        }

        if in_comment {
            if ch == '\n' {
                in_comment = false;
            }
            continue;
        }

        if ch == ';' {
            if !current_symbol.is_empty() {
                tokens.push(Token::Symbol(
                    std::mem::take(&mut current_symbol)
                ));
            }

            in_comment = true;
            continue;
        }

        if ch == '"' {
            if !current_symbol.is_empty() {
                tokens.push(Token::Symbol(
                    std::mem::take(&mut current_symbol)
                ));
            }

            in_string = true;
            continue;
        }

        if ch.is_whitespace() {
            if !current_symbol.is_empty() {
                tokens.push(Token::Symbol(
                    std::mem::take(&mut current_symbol)
                ));
            }
        } else if ch == '(' {
            if !current_symbol.is_empty() {
                tokens.push(Token::Symbol(
                    std::mem::take(&mut current_symbol)
                ));
            }

            tokens.push(Token::LeftParen);
        } else if ch == ')' {
            if !current_symbol.is_empty() {
                tokens.push(Token::Symbol(
                    std::mem::take(&mut current_symbol)
                ));
            }

            tokens.push(Token::RightParen);
        } else if ch == '\'' {
            if !current_symbol.is_empty() {
                tokens.push(Token::Symbol(std::mem::take(&mut current_symbol)));
            }
            tokens.push(Token::Quote); 
        } else {
            current_symbol.push(ch);
        }
    }

    if in_string {
        return Err("Unterminated string".to_string());
    }

    if !current_symbol.is_empty() {
        tokens.push(Token::Symbol(current_symbol));
    }

    Ok(tokens)
}


fn parse_expression(
    tokens: &[Token],
    position: &mut usize,
) -> Result<SExpression, String> {
    match tokens.get(*position) {
        Some(Token::Symbol(name)) => {
            let atom = SExpression::Atom(name.clone());
            *position += 1;
            Ok(atom)
        }

        Some(Token::String(value)) => {
            *position += 1;
            Ok(SExpression::String(value.clone()))
        }

        Some(Token::LeftParen) => {
            *position += 1;

            let mut elements = Vec::new();

            while let Some(token) = tokens.get(*position) {
                match token {
                    Token::RightParen => {
                        *position += 1;
                        return Ok(build_list(elements));
                    }

                    _ => {
                        let expression =
                            parse_expression(tokens, position)?;
                        elements.push(expression);
                    }
                }
            }

            Err("Unclosed list: expected ')'".to_string())
        }

        Some(Token::RightParen) => {
            Err("Unexpected ')'".to_string())
        }

        Some(Token::Quote) => {
            *position += 1;

            let argument = parse_expression(tokens, position)?;

            let quote_symbol = SExpression::Atom("quote".to_string());

            Ok(SExpression::Pair(
                Box::new(quote_symbol),
                Box::new(SExpression::Pair(
                    Box::new(argument),
                    Box::new(SExpression::Empty),
                )),
            ))
        }

        None => Err("Unexpected end of input".to_string()),
    }
}

fn build_list(elements: Vec<SExpression>) -> SExpression {
    elements.into_iter().rev().fold(
        SExpression::Empty,
        |cdr, car| {
            SExpression::Pair(Box::new(car), Box::new(cdr))
        },
    )
}


fn print_expression(expression: &SExpression) -> String {
    match expression {
        SExpression::Atom(name) => name.clone(),

        SExpression::String(value) => {
            let escaped = value
                .replace('\\', "\\\\")
                .replace('"', "\\\"")
                .replace('\n', "\\n")
                .replace('\t', "\\t")
                .replace('\r', "\\r");

            format!("\"{}\"", escaped)
        }

        SExpression::Empty => "()".to_string(),

        SExpression::Pair(_, _) => {
            let mut result = String::from("(");
            let mut current = expression;
            let mut first = true;

            loop {
                match current {
                    SExpression::Pair(car, cdr) => {
                        if !first {
                            result.push(' ');
                        }

                        result.push_str(&print_expression(car));
                        current = cdr;
                        first = false;
                    }

                    SExpression::Empty => break,

                    SExpression::Atom(_) | SExpression::String(_) => {
                        result.push_str(" . ");
                        result.push_str(&print_expression(current));
                        break;
                    }

                    SExpression::Closure { .. } => {
                        result.push_str(" . ");
                        result.push_str(&print_expression(current));
                        break;
                    }
                }
            }

            result.push(')');
            result
        }

        SExpression::Closure {
            parameters,
            body,
            ..
        } => {
            format!(
                "(function {} {})",
                print_expression(parameters),
                print_expression(body)
            )
        }
    }
}


fn repl() {
    println!("Lisp Interpreter");
    println!("Type exit to quit.");

    let mut rho: Environment = Vec::new();
    let mut local_stack = SExpression::Empty;
    let mut buffer = String::new();

    loop {
        if buffer.is_empty() {
            print!("Lisp> ");
        } else {
            print!("....> ");
        }

        io::stdout().flush().unwrap();

        let mut input = String::new();

        match io::stdin().read_line(&mut input) {
            Ok(0) => break,
            Ok(_) => {}
            Err(error) => {
                println!("Error: {error}");
                break;
            }
        }

        let input = input.trim();

        if input == "exit" {
            break;
        }

        if input.is_empty() {
            continue;
        }

        buffer.push_str(input);
        buffer.push('\n');

        let tokens = match tokenize(&buffer) {
            Ok(tokens) => tokens,
            Err(error) => {
                println!("Error: {error}");
                buffer.clear();
                continue;
            }
        };

        if tokens.is_empty() {
            buffer.clear();
            continue;
        }

        let mut balance = 0;

        for token in &tokens {
            match token {
                Token::LeftParen => balance += 1,
                Token::RightParen => balance -= 1,
                _ => {}
            }

            if balance < 0 {
                break;
            }
        }

        if balance < 0 {
            println!("Error: Unexpected closing parenthesis");
            buffer.clear();
            continue;
        }

        if balance > 0 {
            continue;
        }

        buffer.clear();

        let mut position = 0;

        let result = parse_expression(&tokens, &mut position)
            .and_then(|expr| eval(&expr, &mut rho, &mut local_stack))
            .map(|expr| print_expression(&expr));

        match result {
            Ok(output) => println!("{output}"),
            Err(error) => println!("Error: {error}"),
        }
    }
}




fn main() -> Result<(), Box<dyn std::error::Error>> {

    if std::env::args().nth(1).as_deref() == Some("repl") {
        repl();
        return Ok(());
    }

    let tests = fs::read_to_string("test.txt")?;
    let expected = fs::read_to_string("expected.txt")?;

    let test_cases: Vec<&str> = tests.lines().collect();
    let expected_cases: Vec<&str> = expected.lines().collect();

    let mut results = String::new();
    let mut passed = 0;
    let total = test_cases.len();

    let mut rho: Environment = Vec::new();
    let mut local_stack = SExpression::Empty;

    if test_cases.len() != expected_cases.len() {
        return Err("Test and expected files have different line counts".into());
    }

    for (i, (input, expected_output)) in test_cases
        .iter()
        .zip(expected_cases.iter())
        .enumerate()
    {
        let tokens = match tokenize(input) {
            Ok(tokens) => tokens,
            Err(error) => {
                results.push_str(&format!(
                    "Test {}: FAIL (tokenizer error: {})\n",
                    i + 1,
                    error
                ));
                continue;
            }
        };
        let mut position = 0;

        let result = parse_expression(&tokens, &mut position)
            .map_err(|error| error)
            .and_then(|expr| eval(&expr, &mut rho, &mut local_stack))
            .map(|expr| print_expression(&expr));

        match result {
            Ok(actual) if actual == *expected_output => {
                results.push_str(&format!("Test {}: PASS\n", i + 1));
                passed += 1;
            }
            Ok(actual) => {
                results.push_str(&format!(
                    "Test {}: FAIL (expected '{}', got '{}')\n",
                    i + 1, expected_output, actual
                ));
            }
            Err(error) => {
                results.push_str(&format!(
                    "Test {}: FAIL (parse error: {})\n",
                    i + 1, error
                ));
            }
        }
    }

    results.push_str(&format!("\n{}/{} tests passed\n", passed, total));
    fs::write("results.txt", results)?;

    Ok(())
}



