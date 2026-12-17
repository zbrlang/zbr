use crate::ast::Node;
use crate::context::{DiscordContext, EvalResult, FnMeta, FnOutput};
use crate::functions;
use std::cell::RefCell;
use std::collections::HashMap;
use std::collections::HashSet;

thread_local! {
    pub static CURRENT_LOCATION: RefCell<(String, usize)> = RefCell::new((String::new(), 0));
}

/// Groups physical lines into logical statements by tracking brace depth.
/// Lines inside unclosed braces are joined with `\n` so multiline arguments
/// are preserved as a single statement.
fn group_statements(code: &str) -> Vec<String> {
    let mut statements = Vec::new();
    let mut current = String::new();
    let mut depth = 0i32;

    for line in code.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() && depth == 0 {
            continue;
        }
        if trimmed.starts_with("//") && depth == 0 {
            continue;
        }

        if !current.is_empty() {
            current.push('\n');
        }
        current.push_str(trimmed);

        for ch in trimmed.chars() {
            match ch {
                '{' => {
                    depth += 1;
                }
                '}' => {
                    depth -= 1;
                }
                _ => {}
            }
        }

        if depth <= 0 {
            let stmt = current.trim().to_string();
            if !stmt.is_empty() {
                statements.push(stmt);
            }
            current.clear();
            depth = 0;
        }
    }
    if !current.is_empty() {
        let stmt = current.trim().to_string();
        if !stmt.is_empty() {
            statements.push(stmt);
        }
    }
    statements
}

pub const MAX_RUN_SECS: u64 = 30;

pub struct Runtime {
    registry: HashMap<String, FnMeta>,
    aliases: HashMap<String, Node>,
    pub context: DiscordContext,
    pub should_reply: bool,
    pub call_depth: usize,
    pub started: std::time::Instant,
}

impl Runtime {
    pub fn new(context: DiscordContext) -> Self {
        let mut registry = HashMap::new();
        functions::register(&mut registry);
        Runtime {
            registry,
            aliases: HashMap::new(),
            context,
            should_reply: false,
            call_depth: 0,
            started: std::time::Instant::now(),
        }
    }

    pub async fn run(&mut self, node: Node) -> EvalResult {
        self.should_reply = false;
        let mut output = Vec::new();
        let mut fatal_error: Option<String> = None;

        match self.evaluate(node) {
            Ok(fn_output) => match fn_output {
                FnOutput::Text(t) => output.push(t),
                FnOutput::Reply => {
                    self.should_reply = true;
                }
                FnOutput::Empty => {}
                FnOutput::Error(e) => {
                    fatal_error = Some(e);
                }
                FnOutput::UserError(e) => {
                    if !e.is_empty() {
                        fatal_error = Some(e);
                    }
                }
            },
            Err(e) => {
                fatal_error = Some(e);
            }
        }

        if let Some(err) = fatal_error {
            let suppress_text = self.context.suppress_error_text.lock().await.clone();
            let suppress_embed = *self.context.suppress_error_embed.lock().await;

            if suppress_text.is_some() || suppress_embed.is_some() {
                let embeds = self.context.embed.lock().await.clone();
                let ephemeral = *self.context.ephemeral.lock().await;
                let use_channel = self.context.use_channel.lock().await.clone();

                let mut consumed = self.context.consumed_embeds.lock().await.clone();
                for i in 0..embeds.len() {
                    if Some(i) != suppress_embed {
                        consumed.insert(i);
                    }
                }

                let out_text = match suppress_text {
                    Some(ref t) if !t.is_empty() => vec![t.clone()],
                    _ => vec![],
                };

                return EvalResult {
                    output: out_text,
                    should_reply: false,
                    errors: vec![],
                    embeds,
                    consumed_embeds: consumed,
                    ephemeral,
                    use_channel,
                    components: crate::context::ComponentState::default(),
                };
            }

            self.context.embed.lock().await.clear();
            self.context.consumed_embeds.lock().await.clear();
            return EvalResult {
                output: vec![],
                should_reply: false,
                errors: vec![err],
                embeds: vec![],
                consumed_embeds: HashSet::new(),
                ephemeral: false,
                use_channel: None,
                components: crate::context::ComponentState::default(),
            };
        }

        let embeds = self.context.embed.lock().await.clone();
        let consumed_embeds = self.context.consumed_embeds.lock().await.clone();
        let ephemeral = *self.context.ephemeral.lock().await;
        let use_channel = self.context.use_channel.lock().await.clone();
        let components = self.context.components.lock().await.clone();

        EvalResult {
            output,
            should_reply: self.should_reply,
            errors: vec![],
            embeds,
            consumed_embeds,
            ephemeral,
            use_channel,
            components,
        }
    }

    pub fn evaluate(&mut self, node: Node) -> Result<FnOutput, String> {
        self.call_depth += 1;
        let result = if self.started.elapsed().as_secs() >= MAX_RUN_SECS {
            Ok(FnOutput::Error(format!(
                "This command ran for more than {} seconds and was stopped.",
                MAX_RUN_SECS
            )))
        } else if self.call_depth > 100 {
            Ok(FnOutput::Error(
                "Maximum call depth of 100 exceeded. Check for circular function calls."
                    .to_string(),
            ))
        } else {
            self.evaluate_inner(node)
        };
        self.call_depth -= 1;
        result
    }

    pub fn evaluate_inner(&mut self, node: Node) -> Result<FnOutput, String> {
        match node {
            Node::StringLiteral(s) => Ok(FnOutput::Text(s)),
            Node::Concat(segments) => {
                let mut result = String::new();
                for segment in segments {
                    match self.evaluate_inner(segment)? {
                        FnOutput::Text(t) => result.push_str(&t),
                        FnOutput::Reply => {
                            self.should_reply = true;
                        }
                        FnOutput::Empty => {}
                        FnOutput::Error(e) => {
                            return Ok(FnOutput::Error(e));
                        }
                        FnOutput::UserError(e) => {
                            return Ok(FnOutput::UserError(e));
                        }
                    }
                }
                Ok(FnOutput::Text(result))
            }
            Node::FunctionCall { name, args } => {
                // Check if this name is an alias
                if let Some(aliased_node) = self.aliases.get(&name).cloned() {
                    match aliased_node {
                        Node::FunctionCall {
                            name: aliased_name,
                            args: aliased_args,
                        } => {
                            let mut merged_args = aliased_args;
                            merged_args.extend(args);
                            return self.evaluate_inner(Node::FunctionCall {
                                name: aliased_name,
                                args: merged_args,
                            });
                        }
                        _ => {
                            return self.evaluate_inner(aliased_node);
                        }
                    }
                }

                // ── Lazy special cases
                if name == "if" {
                    return self.evaluate_if(args);
                }

                if name == "tryRun" {
                    return self.evaluate_try_run(args);
                }

                if name == "delay" {
                    return self.evaluate_delay(args);
                }

                if name == "repeat" {
                    return self.evaluate_repeat(args);
                }

                if name == "forSplit" {
                    return self.evaluate_for_split(args);
                }

                if name == "forJson" {
                    return self.evaluate_for_json(args);
                }

                if name == "async" {
                    return self.evaluate_async(args);
                }

                if name == "await" {
                    return self.evaluate_await(args);
                }

                if name == "alias" {
                    return self.evaluate_alias(args);
                }

                if name == "eval" {
                    let mut resolved = Vec::new();
                    for arg in args {
                        match self.evaluate_inner(arg)? {
                            FnOutput::Text(t) => resolved.push(t),
                            FnOutput::Reply => {
                                return Ok(FnOutput::Reply);
                            }
                            FnOutput::Empty => resolved.push(String::new()),
                            FnOutput::Error(e) => {
                                return Ok(FnOutput::Error(e));
                            }
                            FnOutput::UserError(e) => {
                                return Ok(FnOutput::UserError(e));
                            }
                        }
                    }
                    let code = resolved.into_iter().next().unwrap_or_default();
                    if code.is_empty() {
                        return Ok(FnOutput::Empty);
                    }
                    let mut eval_output: Vec<String> = Vec::new();
                    let stmts = group_statements(&code);
                    for stmt in stmts {
                        // Crucial: use parse_line and evaluate sequentially for each statement
                        if let Some(node) = crate::parser::parse_line(&stmt, Some(&self.registry)) {
                            match self.evaluate_inner(node)? {
                                FnOutput::Text(t) => eval_output.push(t),
                                FnOutput::Reply => {
                                    return Ok(FnOutput::Reply);
                                }
                                FnOutput::Empty => {}
                                FnOutput::Error(e) => {
                                    return Ok(FnOutput::Error(e));
                                }
                                FnOutput::UserError(e) => {
                                    return Ok(FnOutput::UserError(e));
                                }
                            }
                        }
                    }
                    return Ok(if eval_output.is_empty() {
                        FnOutput::Empty
                    } else {
                        FnOutput::Text(eval_output.join("\n"))
                    });
                }

                // ── Normal eager evaluation ───────────────────────────────────
                let mut resolved = Vec::new();
                for arg in args {
                    match self.evaluate_inner(arg)? {
                        FnOutput::Text(t) => resolved.push(t),
                        FnOutput::Reply => {
                            return Ok(FnOutput::Reply);
                        }
                        FnOutput::Empty => resolved.push(String::new()),
                        FnOutput::Error(e) => {
                            return Ok(FnOutput::Error(e));
                        }
                        FnOutput::UserError(e) => {
                            return Ok(FnOutput::UserError(e));
                        }
                    }
                }

                match self.registry.get(if name.starts_with('Z') {
                    &name[1..]
                } else {
                    &name
                }) {
                    Some(meta) => {
                        let got = resolved.len();
                        if got < meta.min_args {
                            return Err(format!(
                                "Z{} - Too few arguments, expected at least {}, got {}",
                                name, meta.min_args, got
                            ));
                        }
                        if got > meta.max_args {
                            return Err(format!(
                                "Z{} - Too many arguments, expected up to {}, got {}",
                                name, meta.max_args, got
                            ));
                        }
                        let func = meta.func;
                        let context = &self.context;
                        let called = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            func(resolved, context)
                        }));
                        Ok(called.unwrap_or_else(|_| {
                            FnOutput::error(
                                name.trim_start_matches('Z'),
                                "failed unexpectedly, check its arguments",
                            )
                        }))
                    }
                    None => {
                        let hint = crate::functions::suggest(&name, &self.registry)
                            .map(|s| format!(". Did you mean Z{}?", s))
                            .unwrap_or_default();
                        Err(format!("Z{} - Unknown function{}", name, hint))
                    }
                }
            }
        }
    }

    /// Lazy evaluation for Zif{condition;then;else?}
    /// Only the winning branch is evaluated.
    fn evaluate_if(&mut self, args: Vec<Node>) -> Result<FnOutput, String> {
        if args.len() < 2 {
            return Err(
                "Zif - Too few arguments, expected at least 2 (condition and then branch)"
                    .to_string(),
            );
        }

        // Evaluate the condition arg to a string
        let condition_str = match self.evaluate_inner(args[0].clone())? {
            FnOutput::Text(t) => t,
            FnOutput::Empty => String::new(),
            FnOutput::Error(e) => {
                return Ok(FnOutput::Error(e));
            }
            FnOutput::UserError(e) => {
                return Ok(FnOutput::UserError(e));
            }
            FnOutput::Reply => {
                return Ok(FnOutput::Reply);
            }
        };

        // Evaluate the condition
        let result = crate::functions::control::helpers::eval_condition(&condition_str)
            .map_err(|e| format!("Zif - {}", e))?;

        // Pick the branch to evaluate
        let branch_node = if result {
            args.into_iter().nth(1)
        } else {
            args.into_iter().nth(2)
        };

        match branch_node {
            None => Ok(FnOutput::Empty),
            Some(node) => self.evaluate_inner(node),
        }
    }

    /// Lazy evaluation for ZtryRun{code;fallback}
    /// Evaluates code; if it produces an error, evaluates fallback instead.
    fn evaluate_try_run(&mut self, args: Vec<Node>) -> Result<FnOutput, String> {
        if args.is_empty() {
            return Err("ZtryRun - code argument is required".to_string());
        }

        // Try evaluating the first arg (the code branch)
        let result = self.evaluate_inner(args[0].clone())?;

        match result {
            // Error in the code branch — run the fallback if provided
            FnOutput::Error(_) | FnOutput::UserError(_) => match args.into_iter().nth(1) {
                Some(fallback) => self.evaluate_inner(fallback),
                None => Ok(FnOutput::Empty),
            },
            // Success — return the result as-is
            other => Ok(other),
        }
    }

    /// Lazy evaluation for Zdelay{duration;code}
    /// Spawns a background task that sleeps, then evaluates the code block.
    /// NOTE: the task is in-memory and will be cancelled on bot restart.
    fn evaluate_delay(&mut self, args: Vec<Node>) -> Result<FnOutput, String> {
        if args.is_empty() {
            return Ok(FnOutput::error("delay", "duration is required"));
        }
        if args.len() < 2 {
            return Ok(FnOutput::error("delay", "code block is required"));
        }

        let duration_str = match self.evaluate_inner(args[0].clone())? {
            FnOutput::Text(t) => t,
            FnOutput::Empty => String::new(),
            FnOutput::Error(e) => {
                return Ok(FnOutput::Error(e));
            }
            FnOutput::UserError(e) => {
                return Ok(FnOutput::UserError(e));
            }
            FnOutput::Reply => {
                return Ok(FnOutput::Reply);
            }
        };
        if duration_str.is_empty() {
            return Ok(FnOutput::error("delay", "duration is required"));
        }

        let secs: u64 = if duration_str.trim_start().starts_with('-') {
            return Ok(FnOutput::error(
                "delay",
                "duration must be at least 1 second",
            ));
        } else {
            match crate::functions::cooldown::helpers::parse_duration(duration_str.trim()) {
                Ok(s) if s >= 1 => s as u64,
                Ok(_) => {
                    return Ok(FnOutput::error(
                        "delay",
                        "duration must be at least 1 second",
                    ));
                }
                Err(e) => {
                    if e.contains("must be greater than zero") {
                        return Ok(FnOutput::error(
                            "delay",
                            "duration must be at least 1 second",
                        ));
                    }
                    return Ok(FnOutput::error(
                        "delay",
                        format!("invalid duration: '{}'", duration_str),
                    ));
                }
            }
        };

        let ctx = self.context.clone();
        let code_node = args[1].clone();

        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_secs(secs)).await;
            let mut rt = Runtime::new(ctx);
            let _ = rt.evaluate_inner(code_node);
        });

        Ok(FnOutput::Empty)
    }

    /// Lazy evaluation for Zrepeat{N;code}
    /// Runs code N times. ZloopIndex{} returns the current 1-based iteration.
    /// NOTE: nested loops clobber __loop_index/__loop_value of the outer loop.
    fn evaluate_repeat(&mut self, args: Vec<Node>) -> Result<FnOutput, String> {
        if args.len() < 2 {
            return Err("Zrepeat - N and code are required".to_string());
        }

        // Evaluate N eagerly
        let n_str = match self.evaluate_inner(args[0].clone())? {
            FnOutput::Text(t) => t,
            FnOutput::Empty => String::new(),
            FnOutput::Error(e) => {
                return Ok(FnOutput::Error(e));
            }
            FnOutput::UserError(e) => {
                return Ok(FnOutput::UserError(e));
            }
            FnOutput::Reply => {
                return Ok(FnOutput::Reply);
            }
        };

        let n: usize = match n_str.trim().parse::<usize>() {
            Ok(0) | Err(_) => {
                return Ok(FnOutput::error("repeat", "N must be a positive integer"));
            }
            Ok(n) => n,
        };

        if n > 1000 {
            return Ok(FnOutput::error(
                "repeat",
                "maximum loop iterations (1000) exceeded",
            ));
        }

        let body = args.into_iter().nth(1).unwrap();
        let mut output: Vec<String> = Vec::new();

        for i in 1..=n {
            // Write loop state into temp_vars
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    let mut vars = self.context.temp_vars.lock().await;
                    vars.insert("__loop_index".to_string(), i.to_string());
                })
            });

            match self.evaluate_inner(body.clone())? {
                FnOutput::Text(t) => {
                    if !t.is_empty() {
                        output.push(t);
                    }
                }
                FnOutput::Empty => {}
                FnOutput::Reply => {
                    return Ok(FnOutput::Reply);
                }
                e @ FnOutput::Error(_) => {
                    return Ok(e);
                }
                e @ FnOutput::UserError(_) => {
                    return Ok(e);
                }
            }
        }

        Ok(if output.is_empty() {
            FnOutput::Empty
        } else {
            FnOutput::Text(output.join("\n"))
        })
    }

    /// Lazy evaluation for ZforSplit{code}
    /// Iterates over the current split_text. ZloopIndex{} = position (1-based), ZloopValue{} = element.
    /// NOTE: nested loops clobber __loop_index/__loop_value of the outer loop.
    fn evaluate_for_split(&mut self, args: Vec<Node>) -> Result<FnOutput, String> {
        if args.is_empty() {
            return Err("ZforSplit - code is required".to_string());
        }

        // Snapshot split_text before the loop
        let elements: Vec<String> = tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current()
                .block_on(async { self.context.split_text.lock().await.clone() })
        });

        if elements.is_empty() {
            return Ok(FnOutput::error(
                "forSplit",
                "no split text available — call ZtextSplit first",
            ));
        }

        let body = args.into_iter().next().unwrap();
        let mut output: Vec<String> = Vec::new();

        for (i, element) in elements.iter().enumerate() {
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    let mut vars = self.context.temp_vars.lock().await;
                    vars.insert("__loop_index".to_string(), (i + 1).to_string());
                    vars.insert("__loop_value".to_string(), element.clone());
                })
            });

            match self.evaluate_inner(body.clone())? {
                FnOutput::Text(t) => {
                    if !t.is_empty() {
                        output.push(t);
                    }
                }
                FnOutput::Empty => {}
                FnOutput::Reply => {
                    return Ok(FnOutput::Reply);
                }
                e @ FnOutput::Error(_) => {
                    return Ok(e);
                }
                e @ FnOutput::UserError(_) => {
                    return Ok(e);
                }
            }
        }

        Ok(if output.is_empty() {
            FnOutput::Empty
        } else {
            FnOutput::Text(output.join("\n"))
        })
    }

    /// Lazy evaluation for ZforJson{key;...;code}
    /// Iterates over a JSON array at the given key path. Last arg is the code block.
    /// ZloopIndex{} = position (1-based), ZloopValue{} = serialized element.
    /// NOTE: nested loops clobber __loop_index/__loop_value of the outer loop.
    fn evaluate_for_json(&mut self, args: Vec<Node>) -> Result<FnOutput, String> {
        if args.len() < 2 {
            return Ok(FnOutput::error(
                "forJson",
                "at least one key and a code block are required",
            ));
        }

        // All args except the last are key path — evaluate them eagerly
        let key_count = args.len() - 1;
        let mut keys: Vec<String> = Vec::new();
        for arg in args[..key_count].iter() {
            match self.evaluate_inner(arg.clone())? {
                FnOutput::Text(t) => keys.push(t),
                FnOutput::Empty => keys.push(String::new()),
                FnOutput::Error(e) => {
                    return Ok(FnOutput::Error(e));
                }
                FnOutput::UserError(e) => {
                    return Ok(FnOutput::UserError(e));
                }
                FnOutput::Reply => {
                    return Ok(FnOutput::Reply);
                }
            }
        }

        let body = args.into_iter().last().unwrap();

        // Navigate the JSON object to find the array
        let elements: Result<Vec<String>, String> = tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(async {
                let guard = self.context.json_object.lock().await;
                match guard.as_ref() {
                    None => Err("no JSON object — call ZjsonParse first".to_string()),
                    Some(root) => {
                        // Navigate key path by cloning at each step
                        let mut cur: serde_json::Value = root.clone();
                        for key in &keys {
                            cur = match cur {
                                serde_json::Value::Object(map) => map
                                    .get(key.as_str())
                                    .cloned()
                                    .ok_or_else(|| "key path not found".to_string())?,
                                serde_json::Value::Array(arr) => {
                                    let i = key
                                        .parse::<usize>()
                                        .map_err(|_| "key path not found".to_string())?;
                                    arr.get(i)
                                        .cloned()
                                        .ok_or_else(|| "key path not found".to_string())?
                                }
                                _ => {
                                    return Err("key path not found".to_string());
                                }
                            };
                        }
                        match cur {
                            serde_json::Value::Array(arr) => Ok(arr
                                .iter()
                                .map(|v| match v {
                                    serde_json::Value::String(s) => s.clone(),
                                    serde_json::Value::Null => String::new(),
                                    other => other.to_string(),
                                })
                                .collect()),
                            _ => Err("target is not an array".to_string()),
                        }
                    }
                }
            })
        });

        let elements = match elements {
            Ok(e) => e,
            Err(e) => {
                return Ok(FnOutput::error("forJson", e));
            }
        };

        let mut output: Vec<String> = Vec::new();

        for (i, element) in elements.iter().enumerate() {
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    let mut vars = self.context.temp_vars.lock().await;
                    vars.insert("__loop_index".to_string(), (i + 1).to_string());
                    vars.insert("__loop_value".to_string(), element.clone());
                })
            });

            match self.evaluate_inner(body.clone())? {
                FnOutput::Text(t) => {
                    if !t.is_empty() {
                        output.push(t);
                    }
                }
                FnOutput::Empty => {}
                FnOutput::Reply => {
                    return Ok(FnOutput::Reply);
                }
                e @ FnOutput::Error(_) => {
                    return Ok(e);
                }
                e @ FnOutput::UserError(_) => {
                    return Ok(e);
                }
            }
        }

        Ok(if output.is_empty() {
            FnOutput::Empty
        } else {
            FnOutput::Text(output.join("\n"))
        })
    }

    fn evaluate_async(&mut self, args: Vec<Node>) -> Result<FnOutput, String> {
        if args.len() < 2 {
            return Err("Zasync - name and code are required".to_string());
        }
        let name_str = match self.evaluate_inner(args[0].clone())? {
            FnOutput::Text(t) => t.trim().to_string(),
            FnOutput::Empty => {
                return Err("Zasync - name cannot be empty".to_string());
            }
            FnOutput::Error(e) => {
                return Ok(FnOutput::Error(e));
            }
            FnOutput::UserError(e) => {
                return Ok(FnOutput::UserError(e));
            }
            FnOutput::Reply => {
                return Ok(FnOutput::Reply);
            }
        };
        if name_str.is_empty() {
            return Err("Zasync - name cannot be empty".to_string());
        }
        let code_node = args[1].clone();
        let ctx_clone = self.context.clone();
        let handle = tokio::spawn(async move {
            let mut rt = Runtime::new(ctx_clone);
            match rt.evaluate_inner(code_node) {
                Ok(FnOutput::Text(t)) => t,
                _ => String::new(),
            }
        });
        tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(async {
                self.context
                    .async_tasks
                    .lock()
                    .await
                    .insert(name_str, handle);
            })
        });
        Ok(FnOutput::Empty)
    }

    fn evaluate_await(&mut self, args: Vec<Node>) -> Result<FnOutput, String> {
        if args.is_empty() {
            return Err("Zawait - name is required".to_string());
        }
        let name_str = match self.evaluate_inner(args[0].clone())? {
            FnOutput::Text(t) => t.trim().to_string(),
            FnOutput::Empty => {
                return Err("Zawait - name cannot be empty".to_string());
            }
            FnOutput::Error(e) => {
                return Ok(FnOutput::Error(e));
            }
            FnOutput::UserError(e) => {
                return Ok(FnOutput::UserError(e));
            }
            FnOutput::Reply => {
                return Ok(FnOutput::Reply);
            }
        };
        if name_str.is_empty() {
            return Err("Zawait - name cannot be empty".to_string());
        }
        let handle = tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current()
                .block_on(async { self.context.async_tasks.lock().await.remove(&name_str) })
        });
        match handle {
            None => Ok(FnOutput::error(
                "await",
                format!("no async block named '{}'", name_str),
            )),
            Some(h) => {
                let result = tokio::runtime::Handle::current()
                    .block_on(h)
                    .unwrap_or_default();
                Ok(if result.is_empty() {
                    FnOutput::Empty
                } else {
                    FnOutput::Text(result)
                })
            }
        }
    }

    /// Lazy evaluation for Zalias{expression;alias_name}
    /// Registers an alias that substitutes and evaluates the stored AST node.
    fn evaluate_alias(&mut self, args: Vec<Node>) -> Result<FnOutput, String> {
        if args.len() < 2 {
            return Ok(FnOutput::error(
                "alias",
                crate::error_messages::too_few_args(2, args.len()),
            ));
        }

        // Evaluate the alias name eagerly
        let alias_name_raw = match self.evaluate_inner(args[1].clone())? {
            FnOutput::Text(t) => t.trim().to_string(),
            FnOutput::Empty => {
                return Ok(FnOutput::error(
                    "alias",
                    crate::error_messages::required(2, "alias_name"),
                ));
            }
            FnOutput::Error(e) => {
                return Ok(FnOutput::Error(e));
            }
            FnOutput::UserError(e) => {
                return Ok(FnOutput::UserError(e));
            }
            FnOutput::Reply => {
                return Ok(FnOutput::Reply);
            }
        };

        if alias_name_raw.is_empty() {
            return Ok(FnOutput::error(
                "alias",
                crate::error_messages::required(2, "alias_name"),
            ));
        }

        // Validate that the expression is not empty
        if let Node::StringLiteral(ref s) = args[0] {
            if s.trim().is_empty() {
                return Ok(FnOutput::error(
                    "alias",
                    crate::error_messages::required(1, "expression"),
                ));
            }
        }

        // Strip 'Z' if present for consistency
        let alias_name = if alias_name_raw.starts_with('Z') {
            alias_name_raw[1..].to_string()
        } else {
            alias_name_raw
        };

        // Convert StringLiteral starting with Z to FunctionCall
        let aliased_node = if let Node::StringLiteral(ref s) = args[0] {
            if s.starts_with('Z') {
                Node::FunctionCall {
                    name: s[1..].to_string(),
                    args: Vec::new(),
                }
            } else {
                args[0].clone()
            }
        } else {
            args[0].clone()
        };

        // Validate that the aliased node is a known function
        if let Node::FunctionCall { ref name, .. } = aliased_node {
            let fn_name = if name.starts_with('Z') {
                &name[1..]
            } else {
                name
            };
            if !self.registry.contains_key(fn_name) {
                return Ok(FnOutput::error(
                    "alias",
                    crate::error_messages::not_found("function", name),
                ));
            }
        }

        // Store the raw expression node
        self.aliases.insert(alias_name, aliased_node);

        Ok(FnOutput::Empty)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    fn ctx() -> DiscordContext {
        DiscordContext {
            author_id: "1".into(),
            username: "é".into(),
            channel_id: "2".into(),
            guild_id: "3".into(),
            message: "!cmd héllo 😀".into(),
            options: Default::default(),
            bot_id: "4".into(),
            db: None,
            embed: Default::default(),
            http: None,
            cache: Default::default(),
            consumed_embeds: Default::default(),
            options_list: vec![],
            trigger: Some("!cmd".into()),
            timezone: Arc::new(tokio::sync::Mutex::new("UTC".to_string())),
            async_tasks: Default::default(),
            modal_values: Default::default(),
            selected_values: Default::default(),
            temp_vars: Default::default(),
            var_cache: Default::default(),
            command_name: "c".into(),
            cooldown_labels: Default::default(),
            pending_reactions: Default::default(),
            trigger_message_id: None,
            split_text: Default::default(),
            execution_start: std::time::Instant::now(),
            shard_latency: None,
            shard_id: 0,
            total_shards: 1,
            allowed_user_mentions: Default::default(),
            allowed_role_mentions: Default::default(),
            ephemeral: Default::default(),
            use_channel: Default::default(),
            http_headers: Default::default(),
            http_last_status: Default::default(),
            http_last_body: Default::default(),
            json_object: Default::default(),
            suppress_error_text: Default::default(),
            suppress_error_embed: Default::default(),
            components: Default::default(),
            custom_id: None,
            components_v2: Default::default(),
        }
    }

    fn run(line: &str) -> String {
        run_in(ctx(), line)
    }

    fn run_in(context: DiscordContext, line: &str) -> String {
        let mut runtime = Runtime::new(context);
        let node =
            crate::parser::parse_line(line, Some(&runtime.registry)).expect("line should parse");
        match runtime.evaluate(node) {
            Ok(FnOutput::Text(text)) => text,
            Ok(FnOutput::Error(error)) | Ok(FnOutput::UserError(error)) | Err(error) => {
                format!("error: {error}")
            }
            _ => String::new(),
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn bad_input_gives_an_error_instead_of_a_panic() {
        for line in [
            "ZserverName{0}",
            "ZguildExists{0}",
            "ZtimeFormat{9223372036854775807;%Y}",
            "ZcreationDate{1;%é}",
        ] {
            assert!(run(line).starts_with("error:"), "{line} gave {}", run(line));
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn huge_text_is_refused() {
        for line in [
            "ZrepeatText{a;999999999999}",
            "Zpad{a;999999999999}",
            "ZpadLeft{a;999999999999}",
            "ZpadRight{a;999999999999}",
        ] {
            assert!(run(line).starts_with("error:"), "{line} gave {}", run(line));
        }
        assert_eq!(run("ZrepeatText{ab;3}"), "ababab");
        assert_eq!(run("ZreplaceText{a a a;a;aa;999999999999}"), "aa aa aa");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn schedules_can_be_created_listed_and_cancelled() {
        let path =
            std::env::temp_dir().join(format!("zbr-schedule-test-{}.db", std::process::id()));
        let _ = std::fs::remove_file(&path);
        std::env::set_var("DATABASE_URL", format!("sqlite:{}", path.display()));
        let mut context = ctx();
        context.db = Some(Arc::new(crate::db::connect().await));

        let go = |line: &str| run_in(context.clone(), line);
        assert_eq!(go("ZscheduleEvery{daily;1d;;note}"), "");
        assert_eq!(go("ZscheduleCron{morning;0 9 * * *;123}"), "");
        assert_eq!(go("ZscheduleOnce{reminder;2h}"), "");
        assert_eq!(go("ZscheduleList{|}"), "daily|morning|reminder");
        assert_eq!(go("ZscheduleExists{morning}"), "true");
        assert_eq!(go("ZscheduleExists{nope}"), "false");
        assert!(go("ZscheduleNext{morning;%H:%M}").ends_with("09:00"));
        assert!(
            go("ZscheduleNext{daily}").parse::<i64>().unwrap() > chrono::Utc::now().timestamp()
        );
        assert_eq!(go("ZscheduleCancel{morning}"), "");
        assert!(go("ZscheduleCancel{morning}").starts_with("error:"));
        assert_eq!(go("ZscheduleList"), "daily, reminder");

        assert!(go("ZscheduleEvery{fast;10s}").starts_with("error:"));
        assert!(go("ZscheduleCron{bad;* * *}").starts_with("error:"));
        assert!(go("ZscheduleOnce{past;1}").starts_with("error:"));
        assert!(go("ZscheduleEvery{bad name;1h}").starts_with("error:"));

        assert_eq!(go("ZscheduleData{daily}"), "note");
        assert_eq!(go("ZscheduleData"), "");
        assert!(go("ZscheduleData{missing}").starts_with("error:"));

        let pool = context.db.as_ref().unwrap();
        assert_eq!(
            crate::db::due_schedules(pool, "4", i64::MAX)
                .await
                .unwrap()
                .len(),
            2
        );
        assert_eq!(go("ZschedulePause{daily}"), "");
        assert!(go("ZscheduleNext{daily}").starts_with("error:"));
        assert_eq!(
            crate::db::due_schedules(pool, "4", i64::MAX)
                .await
                .unwrap()
                .len(),
            1
        );
        assert_eq!(go("ZscheduleResume{daily}"), "");
        assert_eq!(
            crate::db::due_schedules(pool, "4", i64::MAX)
                .await
                .unwrap()
                .len(),
            2
        );
        assert!(go("ZschedulePause{missing}").starts_with("error:"));
        assert!(go("ZscheduleResume{missing}").starts_with("error:"));
        let long = format!("ZscheduleEvery{{long;1d;;{}}}", "x".repeat(1001));
        assert!(go(&long).starts_with("error:"));
        let _ = std::fs::remove_file(&path);
    }

    async fn components_v2(line: &str) -> (String, Option<Vec<serde_json::Value>>) {
        let mut runtime = Runtime::new(ctx());
        let node =
            crate::parser::parse_line(line, Some(&runtime.registry)).expect("line should parse");
        let text = match runtime.evaluate(node) {
            Ok(FnOutput::Text(text)) => text,
            Ok(FnOutput::Error(error)) | Ok(FnOutput::UserError(error)) | Err(error) => {
                format!("error: {error}")
            }
            _ => String::new(),
        };
        let stored = runtime.context.components_v2.lock().await.clone();
        (text, stored)
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn components_v2_build_a_message() {
        let line = "ZmessageV2{Zcontainer{#5865F2;Zsection{ZtextDisplay{## Hi};ZtextDisplay{second};ZthumbnailV2{https://example.com/a.png;alt}};Zseparator{false;large};ZmediaGallery{ZmediaItem{https://example.com/b.png;;true}};ZactionRow{ZbuttonV2{https://zbrlang.tech/rules;Rules;link;;1};ZbuttonV2{https://zbrlang.tech;Site;link}}};ZtextDisplay{bye}}";
        let (text, stored) = components_v2(line).await;
        assert_eq!(text, "");
        let message = stored.expect("message stored");
        assert_eq!(message.len(), 2);
        let container = &message[0];
        assert_eq!(container["type"], 17);
        assert_eq!(container["accent_color"], 0x5865F2);
        let kinds: Vec<u64> = container["components"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["type"].as_u64().unwrap())
            .collect();
        assert_eq!(kinds, vec![9, 14, 12, 1]);
        assert_eq!(
            container["components"][0]["components"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
        assert_eq!(container["components"][0]["accessory"]["type"], 11);
        assert_eq!(container["components"][1]["spacing"], 2);
        assert_eq!(container["components"][1]["divider"], false);
        assert_eq!(container["components"][2]["items"][0]["spoiler"], true);
        let buttons = container["components"][3]["components"].as_array().unwrap();
        assert_eq!(buttons[0]["url"], "https://zbrlang.tech/rules");
        assert_eq!(buttons[0]["style"], 5);
        assert_eq!(buttons[0]["emoji"]["id"], "1");
        assert_eq!(buttons[1]["url"], "https://zbrlang.tech");
        assert_eq!(message[1]["content"], "bye");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn components_v2_buttons_work_inside_containers() {
        let (text, stored) = components_v2("ZmessageV2{Zcontainer{none;ZtextDisplay{pick};ZactionRow{ZbuttonV2{yes;Yes;success};ZbuttonV2{no;No;danger}}};Zsection{ZtextDisplay{x};ZbuttonV2{more;More}}}").await;
        assert_eq!(text, "");
        assert_eq!(stored.map(|m| m.len()), Some(2));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn components_v2_selects() {
        let line = "ZmessageV2{ZactionRow{ZselectV2{pick;Choose one;;2;;ZselectOptionV2{Red;red;The color red;true;1};ZselectOptionV2{Blue;blue};ZselectOptionV2{Green;green}}};ZactionRow{ZuserSelectV2{people;;0;3}};ZactionRow{ZroleSelectV2{roles}};ZactionRow{ZmentionableSelectV2{both}}}";
        let (text, stored) = components_v2(line).await;
        assert_eq!(text, "");
        let message = stored.expect("message stored");
        let menu = &message[0]["components"][0];
        assert_eq!(menu["type"], 3);
        assert_eq!(menu["custom_id"], "pick");
        assert_eq!(menu["placeholder"], "Choose one");
        assert_eq!(menu["max_values"], 2);
        assert_eq!(menu["options"].as_array().unwrap().len(), 3);
        assert_eq!(menu["options"][0]["default"], true);
        assert_eq!(menu["options"][0]["emoji"]["id"], "1");
        assert_eq!(message[1]["components"][0]["type"], 5);
        assert_eq!(message[1]["components"][0]["min_values"], 0);
        assert_eq!(message[1]["components"][0]["max_values"], 3);
        assert_eq!(message[2]["components"][0]["type"], 6);
        assert_eq!(message[3]["components"][0]["type"], 7);

        for line in [
            "ZactionRow{ZuserSelectV2{u};ZbuttonV2{a;b}}",
            "ZactionRow{ZuserSelectV2{u};ZroleSelectV2{r}}",
            "ZselectV2{pick;;;;}",
            "ZselectV2{pick;;3;1;;ZselectOptionV2{A;a}}",
            "ZselectV2{pick;;;;;just text}",
            "ZselectV2{pick;;;;;ZbuttonV2{a;b}}",
            "ZuserSelectV2{u;;;26}",
            "ZselectOptionV2{only a label}",
            "Zsection{ZtextDisplay{x};ZuserSelectV2{u}}",
        ] {
            let (text, _) = components_v2(line).await;
            assert!(text.starts_with("error:"), "{line} gave {text}");
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn components_v2_reject_bad_layouts() {
        let too_many = format!("ZmessageV2{{{}}}", vec!["Zseparator"; 41].join(";"));
        let long_text = format!("ZmessageV2{{ZtextDisplay{{{}}}}}", "a".repeat(4001));
        let seven = vec!["ZbuttonV2{a;b}"; 6].join(";");
        for line in [
            "ZmessageV2{hello}".to_string(),
            "ZmessageV2{ZbuttonV2{a;b}}".to_string(),
            "Zcontainer{none;ZbuttonV2{a;b}}".to_string(),
            "Zcontainer{red;ZtextDisplay{x}}".to_string(),
            "Zsection{ZtextDisplay{x};ZtextDisplay{y}}".to_string(),
            "Zsection{ZthumbnailV2{https://example.com/a.png}}".to_string(),
            "ZbuttonV2{a}".to_string(),
            "ZbuttonV2{not a url;Go;link}".to_string(),
            "ZthumbnailV2{nope}".to_string(),
            "ZmediaGallery{just text}".to_string(),
            format!("ZactionRow{{{seven}}}"),
            "Zseparator{maybe}".to_string(),
            too_many,
            long_text,
        ] {
            let (text, stored) = components_v2(&line).await;
            assert!(
                text.starts_with("error:") && stored.is_none(),
                "{line} gave {text}"
            );
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn commands_that_run_too_long_are_stopped() {
        let mut runtime = Runtime::new(ctx());
        let node = crate::parser::parse_line("Zrepeat{1000;Zrandom{1;6}}", Some(&runtime.registry))
            .unwrap();
        runtime.started =
            std::time::Instant::now() - std::time::Duration::from_secs(MAX_RUN_SECS + 1);
        match runtime.evaluate(node) {
            Ok(FnOutput::Error(e)) => assert!(e.contains("was stopped"), "{e}"),
            other => panic!("expected a stop, got {:?}", other.map(|_| ())),
        }

        let mut fresh = Runtime::new(ctx());
        let node = crate::parser::parse_line("Zrepeat{3;x}", Some(&fresh.registry)).unwrap();
        assert!(matches!(fresh.evaluate(node), Ok(FnOutput::Text(_))));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn maths_edges_do_not_panic() {
        assert!(run("Zclamp{1;5;0}").starts_with("error:"));
        assert_eq!(run("Zgcd{12;18}"), "6");
        assert_eq!(run("Zlcm{4;6}"), "12");
        assert_eq!(run("ZtimeDiff{10;4}"), "6");
    }
}
