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
    pub loop_depth: usize,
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
            loop_depth: 0,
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
                    if self.loop_signal_set() {
                        break;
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

                if name == "forRange" {
                    return self.evaluate_for_range(args);
                }

                if name == "whileLoop" {
                    return self.evaluate_while_loop(args);
                }

                if name == "switch" {
                    return self.evaluate_switch(args);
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
        self.enter_loop();
        let result = self.evaluate_repeat_inner(args);
        self.leave_loop();
        result
    }

    fn evaluate_repeat_inner(&mut self, args: Vec<Node>) -> Result<FnOutput, String> {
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
            if self.take_loop_signal().as_deref() == Some("break") {
                break;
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
        self.enter_loop();
        let result = self.evaluate_for_split_inner(args);
        self.leave_loop();
        result
    }

    fn evaluate_for_split_inner(&mut self, args: Vec<Node>) -> Result<FnOutput, String> {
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
            if self.take_loop_signal().as_deref() == Some("break") {
                break;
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
        self.enter_loop();
        let result = self.evaluate_for_json_inner(args);
        self.leave_loop();
        result
    }

    fn evaluate_for_json_inner(&mut self, args: Vec<Node>) -> Result<FnOutput, String> {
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
            if self.take_loop_signal().as_deref() == Some("break") {
                break;
            }
        }

        Ok(if output.is_empty() {
            FnOutput::Empty
        } else {
            FnOutput::Text(output.join("\n"))
        })
    }

    fn enter_loop(&mut self) {
        self.loop_depth += 1;
        self.take_loop_signal();
    }

    fn leave_loop(&mut self) {
        self.loop_depth = self.loop_depth.saturating_sub(1);
        self.take_loop_signal();
    }

    fn loop_signal_set(&self) -> bool {
        if self.loop_depth == 0 {
            return false;
        }
        tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(async {
                self.context
                    .temp_vars
                    .lock()
                    .await
                    .contains_key("__loop_signal")
            })
        })
    }

    fn take_loop_signal(&mut self) -> Option<String> {
        tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current()
                .block_on(async { self.context.temp_vars.lock().await.remove("__loop_signal") })
        })
    }

    fn set_loop_vars(&mut self, index: usize, value: String) {
        tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(async {
                let mut vars = self.context.temp_vars.lock().await;
                vars.insert("__loop_index".to_string(), index.to_string());
                vars.insert("__loop_value".to_string(), value);
            })
        });
    }

    fn eval_to_text(&mut self, node: Node) -> Result<Result<String, FnOutput>, String> {
        Ok(match self.evaluate_inner(node)? {
            FnOutput::Text(t) => Ok(t),
            FnOutput::Empty => Ok(String::new()),
            other => Err(other),
        })
    }

    fn evaluate_for_range(&mut self, args: Vec<Node>) -> Result<FnOutput, String> {
        self.enter_loop();
        let result = self.evaluate_for_range_inner(args);
        self.leave_loop();
        result
    }

    fn evaluate_for_range_inner(&mut self, args: Vec<Node>) -> Result<FnOutput, String> {
        if args.len() < 3 {
            return Ok(FnOutput::error(
                "forRange",
                "start, end and code are required",
            ));
        }
        let mut nodes = args.into_iter();
        let start_node = nodes.next().unwrap_or(Node::StringLiteral(String::new()));
        let end_node = nodes.next().unwrap_or(Node::StringLiteral(String::new()));
        let body = nodes.next().unwrap_or(Node::StringLiteral(String::new()));
        let start_text = match self.eval_to_text(start_node)? {
            Ok(t) => t,
            Err(o) => return Ok(o),
        };
        let end_text = match self.eval_to_text(end_node)? {
            Ok(t) => t,
            Err(o) => return Ok(o),
        };
        let start: i64 = match start_text.trim().parse() {
            Ok(v) => v,
            Err(_) => {
                return Ok(FnOutput::error(
                    "forRange",
                    crate::error_messages::expected_integer(1, "start", &start_text),
                ))
            }
        };
        let end: i64 = match end_text.trim().parse() {
            Ok(v) => v,
            Err(_) => {
                return Ok(FnOutput::error(
                    "forRange",
                    crate::error_messages::expected_integer(2, "end", &end_text),
                ))
            }
        };
        let steps = start.abs_diff(end).saturating_add(1);
        if steps > 1000 {
            return Ok(FnOutput::error(
                "forRange",
                "maximum loop iterations (1000) exceeded",
            ));
        }
        let mut output: Vec<String> = Vec::new();
        let mut current = start;
        for i in 0..steps {
            self.set_loop_vars(i as usize + 1, current.to_string());
            match self.evaluate_inner(body.clone())? {
                FnOutput::Text(t) => {
                    if !t.is_empty() {
                        output.push(t);
                    }
                }
                FnOutput::Empty => {}
                other => return Ok(other),
            }
            if self.take_loop_signal().as_deref() == Some("break") {
                break;
            }
            current += if end >= start { 1 } else { -1 };
        }
        Ok(if output.is_empty() {
            FnOutput::Empty
        } else {
            FnOutput::Text(output.join("\n"))
        })
    }

    fn evaluate_while_loop(&mut self, args: Vec<Node>) -> Result<FnOutput, String> {
        self.enter_loop();
        let result = self.evaluate_while_loop_inner(args);
        self.leave_loop();
        result
    }

    fn evaluate_while_loop_inner(&mut self, args: Vec<Node>) -> Result<FnOutput, String> {
        if args.len() < 2 {
            return Ok(FnOutput::error(
                "whileLoop",
                "condition and code are required",
            ));
        }
        let mut nodes = args.into_iter();
        let condition = nodes.next().unwrap_or(Node::StringLiteral(String::new()));
        let body = nodes.next().unwrap_or(Node::StringLiteral(String::new()));
        let max_node = nodes.next();
        let max: usize = match max_node {
            None => 100,
            Some(node) => {
                let text = match self.eval_to_text(node)? {
                    Ok(t) => t,
                    Err(o) => return Ok(o),
                };
                if text.trim().is_empty() {
                    100
                } else {
                    match text.trim().parse::<usize>() {
                        Ok(n) if (1..=1000).contains(&n) => n,
                        _ => {
                            return Ok(FnOutput::error(
                                "whileLoop",
                                crate::error_messages::out_of_range(
                                    3,
                                    "max",
                                    1,
                                    1000,
                                    text.trim().parse::<i64>().unwrap_or(0),
                                ),
                            ))
                        }
                    }
                }
            }
        };
        let mut output: Vec<String> = Vec::new();
        for i in 0..max {
            self.set_loop_vars(i + 1, (i + 1).to_string());
            let condition_text = match self.eval_to_text(condition.clone())? {
                Ok(t) => t,
                Err(o) => return Ok(o),
            };
            let holds = crate::functions::control::helpers::eval_condition(&condition_text)
                .map_err(|e| format!("ZwhileLoop - {}", e))?;
            if !holds {
                break;
            }
            match self.evaluate_inner(body.clone())? {
                FnOutput::Text(t) => {
                    if !t.is_empty() {
                        output.push(t);
                    }
                }
                FnOutput::Empty => {}
                other => return Ok(other),
            }
            if self.take_loop_signal().as_deref() == Some("break") {
                break;
            }
        }
        Ok(if output.is_empty() {
            FnOutput::Empty
        } else {
            FnOutput::Text(output.join("\n"))
        })
    }

    fn evaluate_switch(&mut self, args: Vec<Node>) -> Result<FnOutput, String> {
        if args.len() < 3 {
            return Ok(FnOutput::error(
                "switch",
                crate::error_messages::too_few_args(3, args.len()),
            ));
        }
        let mut nodes = args.into_iter();
        let value_node = nodes.next().unwrap_or(Node::StringLiteral(String::new()));
        let value = match self.eval_to_text(value_node)? {
            Ok(t) => t,
            Err(o) => return Ok(o),
        };
        let rest: Vec<Node> = nodes.collect();
        let mut index = 0;
        while index + 1 < rest.len() {
            let case = match self.eval_to_text(rest[index].clone())? {
                Ok(t) => t,
                Err(o) => return Ok(o),
            };
            if case == value {
                return self.evaluate_inner(rest[index + 1].clone());
            }
            index += 2;
        }
        if index < rest.len() {
            return self.evaluate_inner(rest[index].clone());
        }
        Ok(FnOutput::Empty)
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
    async fn slugify_makes_url_friendly_text() {
        assert_eq!(
            run("Zslugify{Hello, World! It's Ünïcode}"),
            "hello-world-it-s-unicode"
        );
        assert_eq!(run("Zslugify{  A  B  ;_}"), "a_b");
        assert_eq!(run("Zslugify{日本語}"), "");
        assert!(run("Zslugify{}").starts_with("error:"));
        assert!(run("Zslugify{a;toolongsep}").starts_with("error:"));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn json_arrays_can_drop_duplicates() {
        let context = ctx();
        let go = |line: &str| run_in(context.clone(), line);
        assert_eq!(
            go("ZjsonParse{{\"a\":[1,2,2,\"x\",\"x\",3,1],\"b\":5}}"),
            ""
        );
        assert_eq!(go("ZjsonArrayUnique{a}"), "");
        assert_eq!(go("ZjsonGet{a}"), "[1,2,\"x\",3]");
        assert!(go("ZjsonArrayUnique{b}").starts_with("error:"));
        assert!(go("ZjsonArrayUnique{missing}").starts_with("error:"));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn leaderboard_ranks_numeric_values() {
        let path =
            std::env::temp_dir().join(format!("zbr-leaderboard-test-{}.db", std::process::id()));
        let _ = std::fs::remove_file(&path);
        std::env::set_var("DATABASE_URL", format!("sqlite:{}", path.display()));
        let mut context = ctx();
        context.db = Some(Arc::new(crate::db::connect().await));
        let go = |line: &str| run_in(context.clone(), line);

        for (user, xp) in [
            ("10", "50"),
            ("11", "120"),
            ("12", "75"),
            ("13", "not a number"),
        ] {
            assert_eq!(go(&format!("ZsetUserVar{{xp;{xp};{user}}}")), "");
        }
        let top = go("Zleaderboard{xp;2}");
        assert_eq!(
            top,
            r#"[{"rank":1,"userID":"11","value":120},{"rank":2,"userID":"12","value":75}]"#
        );
        assert_eq!(go("ZuserRank{xp;10}"), "3");
        assert_eq!(go("ZuserRank{xp;13}"), "0");
        assert_eq!(go("ZuserRank{xp;999}"), "0");
        assert_eq!(go("Zleaderboard{nothing}"), "[]");
        assert!(go("Zleaderboard{xp;0}").starts_with("error:"));
        assert!(go("Zleaderboard{xp;101}").starts_with("error:"));
        assert!(go("Zleaderboard{xp;many}").starts_with("error:"));
        assert!(go("Zleaderboard{}").starts_with("error:"));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn user_activity_and_entitlement_check_their_input() {
        assert!(run("ZuserActivity{abc}").starts_with("error:"));
        assert!(run("ZuserActivity{1;color}").starts_with("error:"));
        assert_eq!(run("ZuserActivity{1;state}"), "");
        assert!(run("ZhasEntitlement{abc}").starts_with("error:"));
        assert!(run("ZhasEntitlement{1;abc}").starts_with("error:"));
        assert!(run("ZhasEntitlement{1}").starts_with("error:"));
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
        let line = "ZmessageV2{Zcontainer{#5865F2;Zsection{ZtextDisplay{## Hi};ZtextDisplay{second};ZthumbnailV2{https://example.com/a.png;alt}};Zseparator{false;large};ZmediaGallery{ZmediaItem{https://example.com/b.png;;true}};ZactionRow{ZbuttonV2{https://zbrlang.org/rules;Rules;link;;1};ZbuttonV2{https://zbrlang.org;Site;link}}};ZtextDisplay{bye}}";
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
        assert_eq!(buttons[0]["url"], "https://zbrlang.org/rules");
        assert_eq!(buttons[0]["style"], 5);
        assert_eq!(buttons[0]["emoji"]["id"], "1");
        assert_eq!(buttons[1]["url"], "https://zbrlang.org");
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

    #[tokio::test(flavor = "multi_thread")]
    async fn text_and_list_helpers_work() {
        let cases: Vec<(&str, &str)> = vec![
            ("Zacronym{Portable Network Graphics}", "PNG"),
            ("Zacronym{}", "ERR"),
            ("ZbinaryToText{01001000 01101001}", "Hi"),
            ("ZbinaryToText{0100}", "ERR"),
            ("ZbinaryToText{abcdefgh}", "ERR"),
            ("Zcapitalize{hello world}", "Hello world"),
            ("Zcapitalize{}", "ERR"),
            ("ZcenterText{ab;6;*}", "**ab**"),
            ("ZcenterText{abc;6;-}", "-abc--"),
            ("ZcenterText{abc;2}", "abc"),
            ("ZcenterText{abc;0}", "ERR"),
            ("ZcontainsAll{Hello World;hello;WORLD}", "true"),
            ("ZcontainsAll{Hello;hello;bye}", "false"),
            ("ZcontainsAll{Hello}", "ERR"),
            ("ZcontainsAny{Hello;bye;ELL}", "true"),
            ("ZcontainsAny{Hello;bye}", "false"),
            ("ZcontainsAny{Hello}", "ERR"),
            ("ZcountOccurrences{banana;an}", "2"),
            ("ZcountOccurrences{banana;x}", "0"),
            ("ZcountOccurrences{banana}", "ERR"),
            ("ZcountURLs{see https://a.com and http://b.org/x.}", "2"),
            ("ZcountURLs{nothing}", "0"),
            ("ZescapeMarkdown{*hi* _there_}", "\\*hi\\* \\_there\\_"),
            ("ZescapeMarkdown{# title}", "\\# title"),
            ("ZescapeMarkdown{a-b}", "a-b"),
            ("ZescapeRegex{a.b*c}", "a\\.b\\*c"),
            ("ZextractID{<@123456789012345678>}", "123456789012345678"),
            ("ZextractID{<@&987654321098765432>}", "987654321098765432"),
            ("ZextractID{hello}", ""),
            ("ZextractURLs{a https://x.io b http://y.dev/z.;|}", "https://x.io|http://y.dev/z"),
            ("ZextractURLs{https://x.io http://y.dev}", "https://x.io,http://y.dev"),
            ("ZextractURLs{none}", ""),
            ("ZfindNumbers{a1 b-2.5 c30;/}", "1/-2.5/30"),
            ("ZfindNumbers{none}", ""),
            ("Zmorse{SOS}", "... --- ..."),
            ("Zmorse{hi you}", ".... .. / -.-- --- ..-"),
            ("ZfromMorse{... --- ...}", "sos"),
            ("ZfromMorse{.... .. / -.-- --- ..-}", "hi you"),
            ("ZfromMorse{......}", "?"),
            ("Zhash{md5;abc}", "900150983cd24fb0d6963f7d28e17f72"),
            ("Zhash{sha256;abc}", "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"),
            ("Zhash{sha512;abc}", "PRE:ddaf35a193617aba"),
            ("Zhash{sha256;The quick brown fox jumps over the lazy dog;key}", "f7bc83f430538424b13298e6aa6fb143ef4d59a14946175997479dbc2d1a3cd8"),
            ("Zhash{md5;The quick brown fox jumps over the lazy dog;key}", "80070713463e7749b90c2dc24911e275"),
            ("Zhash{sha1;abc}", "ERR"),
            ("Zhash{md5}", "ERR"),
            ("ZhtmlEscape{<a href=\"x\">Tom & 'Jerry'</a>}", "&lt;a href=&quot;x&quot;&gt;Tom &amp; &#39;Jerry&#39;&lt;/a&gt;"),
            ("ZhtmlUnescape{&lt\\;b&gt\\; &amp\\; &#65\\; &#x42\\; &nope\\;}", "<b> & A B &nope;"),
            ("ZisAlpha{Hello}", "true"),
            ("ZisAlpha{Hi5}", "false"),
            ("ZisAlpha{}", "false"),
            ("ZisLower{hello1}", "true"),
            ("ZisLower{Hello}", "false"),
            ("ZisLower{123}", "false"),
            ("ZisUpper{HELLO 1}", "true"),
            ("ZisUpper{Hello}", "false"),
            ("ZisUpper{123}", "false"),
            ("ZisNumeric{12345}", "true"),
            ("ZisNumeric{12.5}", "false"),
            ("ZisNumeric{}", "false"),
            ("ZisPalindrome{A man, a plan, a canal: Panama}", "true"),
            ("ZisPalindrome{hello}", "false"),
            ("ZisPalindrome{}", "false"),
            ("ZisUUID{123e4567-e89b-12d3-a456-426614174000}", "true"),
            ("ZisUUID{nope}", "false"),
            ("ZisUUID{123e4567e89b12d3a456426614174000}", "false"),
            ("ZisValidURL{https://example.com/a?b=1}", "true"),
            ("ZisValidURL{http://example.com;true}", "false"),
            ("ZisValidURL{example.com}", "false"),
            ("ZisValidURL{https://localhost}", "false"),
            ("ZisValidURL{http://127.0.0.1:8080}", "true"),
            ("ZisValidURL{https://a b.com}", "false"),
            ("ZisValidURL{}", "false"),
            ("ZjumpLink{1;2;3}", "https://discord.com/channels/1/2/3"),
            ("ZjumpLink{@me;2;3}", "https://discord.com/channels/@me/2/3"),
            ("ZjumpLink{x;2;3}", "ERR"),
            ("ZjumpLink{1;2}", "ERR"),
            ("ZleetSpeak{Elite Test}", "3l173 7357"),
            ("ZletterEmojis{ab}", "🇦 🇧"),
            ("ZletterEmojis{5}", "5️⃣"),
            ("Zlevenshtein{kitten;sitting}", "3"),
            ("Zlevenshtein{same;same}", "0"),
            ("Zlevenshtein{a}", "ERR"),
            ("Zmention{123456789012345678}", "<@123456789012345678>"),
            ("Zmention{123456789012345678;role}", "<@&123456789012345678>"),
            ("Zmention{123456789012345678;channel}", "<#123456789012345678>"),
            ("Zmention{abc}", "ERR"),
            ("Zmention{1;thing}", "ERR"),
            ("ZnthWord{one two three;2}", "two"),
            ("ZnthWord{one two three;-1}", "three"),
            ("ZnthWord{one two three;9}", ""),
            ("ZnthWord{one two three;-9}", ""),
            ("ZnthWord{one;0}", "ERR"),
            ("ZparseEmoji{hi <a:party:123456789012345678>}", "PRE:{"),
            ("ZparseEmoji{plain}", ""),
            ("ZremoveAccents{Crème Brûlée à la façon}", "Creme Brulee a la facon"),
            ("ZremoveEmojis{hi 😀 there <:x:123456789012345678>!}", "hi  there !"),
            ("Zrot13{Hello}", "Uryyb"),
            ("Zrot13{Uryyb}", "Hello"),
            ("Zsentences{Hi there. How are you? Fine!}", "3"),
            ("Zsentences{no end}", "1"),
            ("Zsentences{}", "ERR"),
            ("Zsimilarity{kitten;sitting}", "57.14"),
            ("Zsimilarity{same;same}", "100"),
            ("Zsimilarity{a;b}", "0"),
            ("ZstripMarkdown{**bold** _it_ ~~x~~ ||s|| `c` [link](https://a.b)}", "bold it x s c link"),
            ("ZstripMarkdown{snake_case_name}", "snake_case_name"),
            ("ZstripMarkdown{> quote}", "quote"),
            ("ZswapCase{Hello World}", "hELLO wORLD"),
            ("ZtextBetween{a [b] c;[;]}", "b"),
            ("ZtextBetween{a [b c;[;]}", ""),
            ("ZtextBetween{abc;x;y}", ""),
            ("ZtextBetween{abc;a}", "ERR"),
            ("ZtextToBinary{Hi}", "01001000 01101001"),
            ("ZtruncateWords{one two three four;2}", "one two..."),
            ("ZtruncateWords{one two three four;2;~}", "one two~"),
            ("ZtruncateWords{one two three four;10}", "one two three four"),
            ("ZtruncateWords{one;0}", "ERR"),
            ("ZurlDecode{a%20b%26c%2F%C3%A9}", "a b&c/é"),
            ("ZurlDecode{100%}", "100%"),
            ("ZurlDecode{%zz}", "%zz"),
            ("ZurlEncode{a b&c/é}", "a%20b%26c%2F%C3%A9"),
            ("ZurlEncode{safe-text_1.~}", "safe-text_1.~"),
            ("ZvowelCount{Education é}", "6"),
            ("ZvowelCount{rhythm}", "0"),
            ("ZwrapText{the quick brown fox;10}", "the quick\nbrown fox"),
            ("ZwrapText{abcdefghij;4}", "abcd\nefgh\nij"),
            ("ZwrapText{a;1}", "ERR"),
            ("Zzalgo{hi}", "PRE:h"),
            ("Zzalgo{}", "ERR"),
            ("ZlistAverage{1,2,3,4}", "2.5"),
            ("ZlistAverage{1|2|6;|}", "3"),
            ("ZlistAverage{a,b}", "ERR"),
            ("ZlistAverage{}", "ERR"),
            ("ZlistSum{1,2,3.5}", "6.5"),
            ("ZlistSum{}", "0"),
            ("ZlistSum{1,x}", "ERR"),
            ("ZlistMin{4,2,9}", "2"),
            ("ZlistMin{}", "ERR"),
            ("ZlistMax{4,2,9}", "9"),
            ("ZlistMax{}", "ERR"),
            ("ZlistChunk{a,b,c,d,e;2}", "[[\"a\",\"b\"],[\"c\",\"d\"],[\"e\"]]"),
            ("ZlistChunk{a,b;0}", "ERR"),
            ("ZlistChunk{;2}", "[]"),
            ("ZlistContains{a,b,c;b}", "true"),
            ("ZlistContains{a,b,c;d}", "false"),
            ("ZlistContains{a,b,c}", "ERR"),
            ("ZlistIndexOf{a,b,c;c}", "3"),
            ("ZlistIndexOf{a,b,c;z}", "-1"),
            ("ZlistInsert{a,c;2;b}", "a,b,c"),
            ("ZlistInsert{a,c;3;d}", "a,c,d"),
            ("ZlistInsert{a,c;9;x}", "ERR"),
            ("ZlistInsert{;1;x}", "x"),
            ("ZlistRemove{a,b,a,c;a}", "b,c"),
            ("ZlistRemove{a;a}", ""),
            ("ZlistSample{x}", "x"),
            ("ZlistSample{}", ""),
            ("ZlistSample{a,b}", "ONEOF:a|b"),
            ("ZlistSlice{a,b,c,d;2;3}", "b,c"),
            ("ZlistSlice{a,b,c,d;3}", "c,d"),
            ("ZlistSlice{a,b;5}", ""),
            ("ZlistSlice{a,b;2;1}", ""),
            ("ZlistSlice{a,b;0}", "ERR"),
            ("ZlistSort{pear,Apple,fig}", "Apple,fig,pear"),
            ("ZlistSort{10,9,100;,;desc}", "100,10,9"),
            ("ZlistSort{10,9,100}", "9,10,100"),
            ("ZlistSort{a;,;up}", "ERR"),
            ("ZlistSort{}", ""),
            ("ZlistUnique{a,b,a,c,b}", "a,b,c"),
            ("ZlistUnique{}", ""),
            ("ZlistUnique{a|b|a;|}", "a|b"),
            ("ZlistDifference{a,b,c,b;b}", "a,c"),
            ("ZlistDifference{a;a}", ""),
            ("ZlistIntersection{a,b,c,a;a,c,d}", "a,c"),
            ("ZlistIntersection{a;b}", ""),
        ];
        let mut failures = Vec::new();
        for (line, want) in cases {
            let got = run(line);
            let good = if want == "ERR" {
                got.starts_with("error:")
            } else if let Some(prefix) = want.strip_prefix("PRE:") {
                got.starts_with(prefix)
            } else if let Some(options) = want.strip_prefix("ONEOF:") {
                options.split('|').any(|option| option == got)
            } else {
                got == want
            };
            if !good {
                failures.push(format!("{line} => {got:?} (wanted {want:?})"));
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn data_and_time_helpers_work() {
        let cases: Vec<(&str, &str)> = vec![
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonArrayChunk{2;a}\nZjsonGet{a}", "[[3,1],[2,2]]"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonArrayChunk{0;a}", "ERR"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonArrayChunk{2;s}", "ERR"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonArrayContains{2;a}", "true"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonArrayContains{9;a}", "false"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonArrayContains{x;missing}", "ERR"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonArrayFilter{id;>;1;n}", "[{\"id\":2,\"v\":\"y\"}]"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonArrayFilter{v;==;x;n}", "[{\"id\":1,\"v\":\"x\"}]"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonArrayFilter{v;contains;X;n}", "[{\"id\":1,\"v\":\"x\"}]"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonArrayFilter{id;~;1;n}", "ERR"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonArrayFind{id;2;v;n}", "y"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonArrayFind{id;9;v;n}", ""),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonArrayFindIndex{id;2;n}", "1"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonArrayFindIndex{id;9;n}", "-1"),
            ("ZjsonParse{{\"m\":[[1,2],[3],4]}}\nZjsonArrayFlatten{m}\nZjsonGet{m}", "[1,2,3,4]"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonArrayInsert{1;9;a}\nZjsonGet{a}", "[3,9,1,2,2]"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonArrayInsert{9;9;a}", "ERR"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonArrayMax{a}", "3"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonArrayMax{s}", "ERR"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonArrayMin{a}", "1"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonArrayMin{s}", "ERR"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonArraySum{a}", "8"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonArraySum{n}", "ERR"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonArrayRandom{a}", "ONEOF:3|1|2"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonArrayRandom{s}", "ERR"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonArrayRemove{id;1;n}\nZjsonArrayCount{n}", "1"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonArrayRemove{id;9;n}\nZjsonArrayCount{n}", "2"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonArrayShuffle{a}\nZjsonArrayCount{a}", "4"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonArrayShuffle{s}", "ERR"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonArraySlice{1;3;a}\nZjsonGet{a}", "[1,2]"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonArraySlice{2;;a}\nZjsonGet{a}", "[2,2]"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonArraySlice{9;;a}\nZjsonGet{a}", "[]"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonArraySlice{0;x;a}", "ERR"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonArrayUpdate{id;2;v;z;n}\nZjsonArrayFind{id;2;v;n}", "z"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonArrayUpdate{id;2;;z;n}", "ERR"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonArrayUpsert{id;2;{\"id\":2,\"v\":\"new\"};n}\nZjsonArrayFind{id;2;v;n}", "new"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonArrayUpsert{id;7;{\"id\":7};n}\nZjsonArrayCount{n}", "3"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonArrayUpsert{id;7;notjson;n}", "ERR"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonKeys{}", "[\"a\",\"n\",\"o\",\"s\"]"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonKeys{o}", "[\"a\",\"b\"]"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonKeys{s}", "ERR"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonValues{o}", "[2,1]"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonValues{a}", "ERR"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonLength{a}", "4"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonLength{o}", "2"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonLength{s}", "2"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonLength{}", "4"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonLength{zzz}", "ERR"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonType{o}", "object"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonType{a}", "array"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonType{s}", "string"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonType{a;0}", "number"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonType{zzz}", "none"),
            ("ZjsonValidate{[1,2]}", "true"),
            ("ZjsonValidate{{not json}}", "false"),
            ("ZjsonValidate{}", "ERR"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonQuery{n[1].v}", "y"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonQuery{o.b}", "1"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonQuery{a[0]}", "3"),
            ("ZjsonParse{{\"a\":[3,1,2,2],\"o\":{\"b\":1,\"a\":2},\"s\":\"hi\",\"n\":[{\"id\":1,\"v\":\"x\"},{\"id\":2,\"v\":\"y\"}]}}\nZjsonQuery{zzz.q}", ""),
            ("Zaverage{1;2;3;4}", "2.5"),
            ("Zaverage{}", "ERR"),
            ("Zaverage{a}", "ERR"),
            ("Zmedian{3;1;2}", "2"),
            ("Zmedian{1;2;3;4}", "2.5"),
            ("Zmedian{}", "ERR"),
            ("Zvariance{2;4;4;4;5;5;7;9}", "4"),
            ("Zvariance{}", "ERR"),
            ("Zstddev{2;4;4;4;5;5;7;9}", "2"),
            ("Zstddev{}", "ERR"),
            ("Zsine{90;degrees}", "1"),
            ("Zsine{0}", "0"),
            ("Zcosine{0}", "1"),
            ("Zcosine{180;degrees}", "-1"),
            ("Ztangent{45;degrees}", "1"),
            ("Ztangent{1;turns}", "ERR"),
            ("Zdegrees{3.141592653589793}", "180"),
            ("Zradians{180}", "3.141593"),
            ("Zexp{0}", "1"),
            ("Zexp{1}", "2.718282"),
            ("Zexp{1000}", "ERR"),
            ("Zlog10{1000}", "3"),
            ("Zlog10{0}", "ERR"),
            ("Zlogarithm{8;2}", "3"),
            ("Zlogarithm{1}", "0"),
            ("Zlogarithm{8;1}", "ERR"),
            ("Zlogarithm{-1}", "ERR"),
            ("ZmathConstant{pi;2}", "3.14"),
            ("ZmathConstant{tau;0}", "6"),
            ("ZmathConstant{pi}", "3.141592653589793"),
            ("ZmathConstant{x}", "ERR"),
            ("Zsign{-5}", "-1"),
            ("Zsign{0}", "0"),
            ("Zsign{2.5}", "1"),
            ("Zfibonacci{10}", "55"),
            ("Zfibonacci{0}", "0"),
            ("Zfibonacci{181}", "ERR"),
            ("Zcombinations{5;2}", "10"),
            ("Zcombinations{5;5}", "1"),
            ("Zcombinations{2;5}", "0"),
            ("Zcombinations{1000;500}", "ERR"),
            ("Zpermutations{5;2}", "20"),
            ("Zpermutations{5;0}", "1"),
            ("Zpermutations{2;5}", "0"),
            ("Zpermutations{1000;900}", "ERR"),
            ("ZdigitSum{1234}", "10"),
            ("ZdigitSum{-99}", "18"),
            ("ZdigitSum{12a}", "ERR"),
            ("Zdistance2D{0;0;3;4}", "5"),
            ("Zdistance2D{1;1;1;1}", "0"),
            ("Zdistance2D{1;1;1}", "ERR"),
            ("ZformatExponential{9.8e3}", "9800"),
            ("ZformatExponential{9800;2}", "9.80e+03"),
            ("ZformatExponential{0.00012;1}", "1.2e-04"),
            ("ZformatExponential{abc}", "ERR"),
            ("ZtoBinary{10}", "1010"),
            ("ZtoBinary{-5}", "-101"),
            ("ZtoBinary{x}", "ERR"),
            ("ZfromBinary{1010}", "10"),
            ("ZfromBinary{-101}", "-5"),
            ("ZfromBinary{102}", "ERR"),
            ("ZisPrime{97}", "true"),
            ("ZisPrime{1}", "false"),
            ("ZisPrime{100}", "false"),
            ("ZisPrime{2}", "true"),
            ("ZisPrime{-3}", "ERR"),
            ("ZmapRange{5;0;10;0;100}", "50"),
            ("ZmapRange{5;1;1;0;1}", "ERR"),
            ("ZnumberToWords{0}", "zero"),
            ("ZnumberToWords{42}", "forty-two"),
            ("ZnumberToWords{1234}", "one thousand two hundred thirty-four"),
            ("ZnumberToWords{-7}", "minus seven"),
            ("ZnumberToWords{1000000}", "one million"),
            ("ZnumberToWords{1.5}", "ERR"),
            ("ZrandomNormal{5;0}", "5"),
            ("ZrandomNormal{0;1}", "OK"),
            ("ZrandomNormal{0;-1}", "ERR"),
            ("ZunitConvert{1;km;mi}", "0.621371"),
            ("ZunitConvert{100;c;f}", "212"),
            ("ZunitConvert{32;f;c}", "0"),
            ("ZunitConvert{1;lb;kg}", "0.453592"),
            ("ZunitConvert{1;kg;m}", "ERR"),
            ("ZunitConvert{1;foo;m}", "ERR"),
            ("ZunitConvert{1;c;m}", "ERR"),
            ("ZcurrencyFormat{1234.5}", "$1,234.50"),
            ("ZcurrencyFormat{1234567.891;€;1}", "€1,234,567.9"),
            ("ZcurrencyFormat{-5.5}", "-$5.50"),
            ("ZcurrencyFormat{0}", "$0.00"),
            ("ZcurrencyFormat{1000;;0}", "1,000"),
            ("ZcurrencyFormat{x}", "ERR"),
            ("ZaddTime{100;1h}", "3700"),
            ("ZaddTime{100;2d}", "172900"),
            ("ZaddTime{100;x}", "ERR"),
            ("ZaddTime{abc;1h}", "ERR"),
            ("ZsubtractTime{3700;1h}", "100"),
            ("ZsubtractTime{100;1h}", "-3500"),
            ("ZsubtractTime{100;x}", "ERR"),
            ("ZageFrom{0}", "OK"),
            ("ZageFrom{x}", "ERR"),
            ("ZcalendarWeek", "OK"),
            ("Zweekday", "OK"),
            ("ZcountdownText{0}", "0s"),
            ("ZcountdownText{x}", "ERR"),
            ("ZdaysInMonth{2;2024}", "29"),
            ("ZdaysInMonth{2;2023}", "28"),
            ("ZdaysInMonth{12;2024}", "31"),
            ("ZdaysInMonth{13}", "ERR"),
            ("ZdaysInMonth{}", "OK"),
            ("ZdiscordTimestamp{1700000000;R}", "<t:1700000000:R>"),
            ("ZdiscordTimestamp{1700000000}", "<t:1700000000:f>"),
            ("ZdiscordTimestamp{1;x}", "ERR"),
            ("ZdiscordTimestamp{}", "ERR"),
            ("ZstartOfDay{1700000000;UTC}", "1699920000"),
            ("ZstartOfDay{x}", "ERR"),
            ("ZstartOfDay{1;Nowhere/Land}", "ERR"),
            ("ZendOfDay{1700000000;UTC}", "1700006399"),
            ("ZendOfDay{x}", "ERR"),
            ("ZstartOfWeek{1700000000;UTC}", "1699833600"),
            ("ZstartOfWeek{x}", "ERR"),
            ("ZisLeapYear{2024}", "true"),
            ("ZisLeapYear{1900}", "false"),
            ("ZisLeapYear{2000}", "true"),
            ("ZisLeapYear{0}", "ERR"),
            ("ZisWeekend{1700000000;UTC}", "false"),
            ("ZisWeekend{1700345600;UTC}", "true"),
            ("ZisWeekend{x}", "ERR"),
            ("ZparseDate{2024-01-01 00:00:00;;UTC}", "1704067200"),
            ("ZparseDate{2024-01-01;;UTC}", "1704067200"),
            ("ZparseDate{2024-01-01T00:00:00Z}", "1704067200"),
            ("ZparseDate{01/01/2024;%d/%m/%Y;UTC}", "1704067200"),
            ("ZparseDate{nope;;UTC}", "ERR"),
            ("ZparseDate{2024-01-01;;Nowhere/Land}", "ERR"),
            ("ZparseDuration{1h30m}", "5400"),
            ("ZparseDuration{2 days}", "172800"),
            ("ZparseDuration{3:50}", "230"),
            ("ZparseDuration{1:02:03}", "3723"),
            ("ZparseDuration{1h30m;minutes}", "90"),
            ("ZparseDuration{90}", "90"),
            ("ZparseDuration{soon}", "ERR"),
            ("ZparseDuration{1h;years}", "ERR"),
            ("ZtimeUntil{0}", "0"),
            ("ZtimeUntil{x}", "ERR"),
            ("ZtimezoneConvert{2024-01-01 12:00;UTC;Asia/Tokyo}", "2024-01-01 21:00:00"),
            ("ZtimezoneConvert{2024-01-01 12:00;UTC;Asia/Tokyo;%H:%M}", "21:00"),
            ("ZtimezoneConvert{nope;UTC;Asia/Tokyo}", "ERR"),
            ("ZtimezoneConvert{2024-01-01 12:00;UTC;Nowhere/Land}", "ERR"),
            ("ZtimezoneOffset{Asia/Tokyo}", "+09:00"),
            ("ZtimezoneOffset{UTC}", "+00:00"),
            ("ZtimezoneOffset{Nowhere/Land}", "ERR"),
            ("ZtoOrdinal{1}", "1st"),
            ("ZtoOrdinal{2}", "2nd"),
            ("ZtoOrdinal{3}", "3rd"),
            ("ZtoOrdinal{4}", "4th"),
            ("ZtoOrdinal{11}", "11th"),
            ("ZtoOrdinal{12}", "12th"),
            ("ZtoOrdinal{13}", "13th"),
            ("ZtoOrdinal{21}", "21st"),
            ("ZtoOrdinal{112}", "112th"),
            ("ZtoOrdinal{x}", "ERR"),
        ];
        let mut failures = Vec::new();
        for (line, want) in cases {
            let context = ctx();
            let mut got = String::new();
            for part in line.split('\n') {
                got = run_in(context.clone(), part);
            }
            let good = if want == "OK" {
                !got.starts_with("error:")
            } else if want == "ERR" {
                got.starts_with("error:")
            } else if let Some(prefix) = want.strip_prefix("PRE:") {
                got.starts_with(prefix)
            } else if let Some(options) = want.strip_prefix("ONEOF:") {
                options.split('|').any(|option| option == got)
            } else {
                got == want
            };
            if !good {
                failures.push(format!("{line} => {got:?} (wanted {want:?})"));
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn flow_and_tools_helpers_work() {
        let cases: Vec<(&str, &str)> = vec![
            ("Zcoalesce{;;b;c}", "b"),
            ("Zcoalesce{a;b}", "a"),
            ("Zcoalesce{;}", ""),
            ("ZisEmpty{}", "true"),
            ("ZisEmpty{ }", "true"),
            ("ZisEmpty{a}", "false"),
            ("ZisEmail{hello@example.com}", "true"),
            ("ZisEmail{a.b+c@sub.example.org}", "true"),
            ("ZisEmail{hello@}", "false"),
            ("ZisEmail{hello}", "false"),
            ("ZisEmail{a b@c.com}", "false"),
            ("ZisSnowflake{123456789012345678}", "true"),
            ("ZisSnowflake{123}", "false"),
            ("ZisSnowflake{abcdefghijklmnopqr}", "false"),
            ("ZisSnowflake{}", "false"),
            ("Zswitch{b;a;1;b;2;3}", "2"),
            ("Zswitch{z;a;1;b;2;3}", "3"),
            ("Zswitch{z;a;1}", ""),
            ("Zswitch{a;a;ok;b;ZjsonGet{}}", "ok"),
            ("Zswitch{a}", "ERR"),
            ("ZforRange{1;3;ZloopValue{}}", "1\n2\n3"),
            ("ZforRange{3;1;ZloopValue{}}", "3\n2\n1"),
            ("ZforRange{1;5;ZloopValue{}Zif{ZloopValue{}==3;ZbreakLoop{}}}", "1\n2\n3"),
            ("ZforRange{1;4;Zif{ZloopValue{}==2;ZcontinueLoop{}}ZloopValue{}}", "1\n3\n4"),
            ("ZforRange{1;5000;x}", "ERR"),
            ("ZforRange{a;3;x}", "ERR"),
            ("ZforRange{1;3}", "ERR"),
            ("ZwhileLoop{ZloopIndex{}<=3;ZloopIndex{}}", "1\n2\n3"),
            ("ZwhileLoop{1==1;x;2}", "x\nx"),
            ("ZwhileLoop{1==2;x}", ""),
            ("ZwhileLoop{1==1;x;0}", "ERR"),
            ("Zarg{1}", "héllo"),
            ("Zarg{0}", "ERR"),
            ("Zarg{-1}", "😀"),
            ("Zarg{3}", ""),
            ("ZargsFrom{3}", ""),
            ("Zarg{x}", "ERR"),
            ("ZargsFrom{1}", "héllo 😀"),
            ("ZargsFrom{0}", "ERR"),
            ("ZlastArg", "😀"),
            ("ZcommandPrefix", "!cmd"),
            ("ZhttpBasicAuth{u;p}\nZhttpGetHeader{Authorization}", "Basic dTpw"),
            ("ZhttpBasicAuth{u}", "ERR"),
            ("ZhttpBearer{abc}\nZhttpGetHeader{Authorization}", "Bearer abc"),
            ("ZhttpBearer{}", "ERR"),
            ("ZhttpBody", ""),
            ("ZhttpGetAllHeaders", ""),
            ("ZhttpLatency", "0"),
            ("ZhttpQuery{page;2}", ""),
            ("ZhttpQuery{}", "ERR"),
            ("ZhttpFormField{name;Ada}", ""),
            ("ZhttpFormField{}", "ERR"),
            ("ZhttpRetry{2}", ""),
            ("ZhttpRetry{9}", "ERR"),
            ("ZhttpRetry{x}", "ERR"),
            ("ZhttpTimeout{10}", ""),
            ("ZhttpTimeout{0}", "ERR"),
            ("ZhttpTimeout{99}", "ERR"),
            ("ZhexToInt{#ff0000}", "16711680"),
            ("ZhexToInt{00f}", "255"),
            ("ZhexToInt{zz}", "ERR"),
            ("ZintToHex{16711680}", "#ff0000"),
            ("ZintToHex{-1}", "ERR"),
            ("ZintToHex{16777216}", "ERR"),
            ("ZhslToRgb{0;100;50}", "255, 0, 0"),
            ("ZhslToRgb{0;0;100}", "255, 255, 255"),
            ("ZhslToRgb{x;0;0}", "ERR"),
            ("ZrgbToHsl{255;0;0}", "0, 100, 50"),
            ("ZrgbToHsl{0;0;0}", "0, 0, 0"),
            ("ZrgbToHsl{256;0;0}", "ERR"),
            ("ZcolorBlend{#000000;#ffffff}", "#808080"),
            ("ZcolorBlend{#000000;#ffffff;0}", "#000000"),
            ("ZcolorBlend{#000000;#ffffff;1}", "#ffffff"),
            ("ZcolorBlend{nope;#ffffff}", "ERR"),
            ("ZcolorLighten{#000000;50}", "#808080"),
            ("ZcolorLighten{#123456;0}", "#123456"),
            ("ZcolorLighten{x;50}", "ERR"),
            ("ZcolorDarken{#ffffff;50}", "#808080"),
            ("ZcolorDarken{#123456;0}", "#123456"),
            ("ZcolorDarken{x;50}", "ERR"),
            ("ZcolorContrast{#000000;#ffffff}", "21"),
            ("ZcolorContrast{#336699;#336699}", "1"),
            ("ZcolorContrast{x;#fff}", "ERR"),
            ("ZisLightColor{#ffffff}", "true"),
            ("ZisLightColor{#000000}", "false"),
            ("ZisLightColor{x}", "ERR"),
            ("ZcolorName{#ff0000}", "red"),
            ("ZcolorName{#fe0101}", "red"),
            ("ZcolorName{#000}", "black"),
            ("ZcolorName{x}", "ERR"),
            ("Zcrc32{123456789}", "cbf43926"),
            ("Zcrc32{abc}", "352441c2"),
            ("Zcrc32{}", "ERR"),
            ("Zsha1{abc}", "a9993e364706816aba3e25717850c26c9cd0d89d"),
            ("Zsha1{The quick brown fox jumps over the lazy dog}", "2fd4e1c67a2d28fced849ee1bb76e7391b93eb12"),
            ("Zsha1{}", "ERR"),
            ("Zsha512{abc}", "PRE:ddaf35a193617aba"),
            ("Zsha512{}", "ERR"),
            ("ZcharCount{Znanoid{}}", "21"),
            ("ZcharCount{Znanoid{8}}", "8"),
            ("Znanoid{0}", "ERR"),
            ("ZcharCount{ZrandomHex{8}}", "8"),
            ("ZrandomHex{0}", "ERR"),
            ("ZcharCount{ZrandomPassword{12}}", "12"),
            ("ZcharCount{ZrandomPassword{4;false}}", "4"),
            ("ZrandomPassword{3}", "ERR"),
            ("ZprogressBar{5;10;10;#;-}", "#####-----"),
            ("ZprogressBar{5;10}", "█████░░░░░"),
            ("ZprogressBar{20;10;4;#;-}", "####"),
            ("ZprogressBar{1;0}", "ERR"),
            ("ZparsePermissions{8}", "Administrator"),
            ("ZparsePermissions{3072}", "ViewChannel, SendMessages"),
            ("ZparsePermissions{3072;|}", "ViewChannel|SendMessages"),
            ("ZparsePermissions{0}", ""),
            ("ZparsePermissions{x}", "ERR"),
            ("ZfindGuild{nothing here}", ""),
            ("ZfindGuild{}", "ERR"),
            ("Ztitle{Hi}\nZclearEmbed\nZembedToJson", "{}"),
            ("ZclearEmbed{11}", "ERR"),
            ("ZembedFieldCount", "0"),
            ("ZaddField{a;b}\nZaddField{c;d}\nZembedFieldCount", "2"),
            ("ZembedFieldCount{0}", "ERR"),
            ("ZembedLength", "0"),
            ("Ztitle{Hi}\nZaddField{a;bc}\nZembedLength", "5"),
            ("ZaddField{a;b}\nZaddField{c;d}\nZremoveField{1}\nZembedFieldCount", "1"),
            ("ZremoveField{1}", "ERR"),
            ("ZremoveField{0}", "ERR"),
            ("ZaddField{a;b}\nZeditField{1;x;y;true}\nZembedToJson", "{\"fields\":[{\"inline\":true,\"name\":\"x\",\"value\":\"y\"}]}"),
            ("ZeditField{1;x;y}", "ERR"),
            ("ZembedToJson", "{}"),
            ("Ztitle{Hi}\nZdescription{There}\nZembedToJson", "{\"description\":\"There\",\"title\":\"Hi\"}"),
            ("ZembedFromJson{{\"title\":\"Hi\",\"color\":255,\"fields\":[{\"name\":\"a\",\"value\":\"b\"}]}}\nZembedToJson", "{\"color\":255,\"fields\":[{\"inline\":false,\"name\":\"a\",\"value\":\"b\"}],\"title\":\"Hi\"}"),
            ("ZembedFromJson{{\"color\":\"red\"}}", "ERR"),
            ("ZembedFromJson{{\"fields\":[{\"name\":\"a\"}]}}", "ERR"),
            ("ZembedFromJson{nope}", "ERR"),
            ("ZembedFromJson{[1]}", "ERR"),
            ("ZaiSummarize{notakey;hello}", "ERR"),
            ("ZaiSummarize{AIza}", "ERR"),
            ("ZaiSummarize{AIza;x;0}", "ERR"),
            ("ZaiTranslate{notakey;hello;French}", "ERR"),
            ("ZaiTranslate{AIza;hello}", "ERR"),
            ("ZaiRewrite{notakey;hello;formal}", "ERR"),
            ("ZaiRewrite{AIza;hello}", "ERR"),
            ("ZaiSentiment{notakey;hello}", "ERR"),
            ("ZaiSentiment{AIza}", "ERR"),
            ("ZaiModerate{notakey;hello}", "ERR"),
            ("ZaiModerate{AIza}", "ERR"),
        ];
        let mut failures = Vec::new();
        for (line, want) in cases {
            let context = ctx();
            let mut got = String::new();
            for part in line.split('\n') {
                got = run_in(context.clone(), part);
            }
            let good = if want == "OK" {
                !got.starts_with("error:")
            } else if want == "ERR" {
                got.starts_with("error:")
            } else if let Some(prefix) = want.strip_prefix("PRE:") {
                got.starts_with(prefix)
            } else if let Some(options) = want.strip_prefix("ONEOF:") {
                options.split('|').any(|option| option == got)
            } else {
                got == want
            };
            if !good {
                failures.push(format!("{line} => {got:?} (wanted {want:?})"));
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn variables_schedule_monetization_helpers_work() {
        let cases: Vec<(&str, &str)> = vec![
            ("ZincrVar{hits}", "1"),
            ("ZincrVar{hits;5}", "6"),
            ("ZincrVar{hits;1.5}", "7.5"),
            ("ZincrVar{hits;x}", "ERR"),
            ("ZsetVar{word;hello}", ""),
            ("ZincrVar{word}", "ERR"),
            ("ZincrVar{}", "ERR"),
            ("ZdecrVar{lives;3}", "-3"),
            ("ZdecrVar{lives}", "-4"),
            ("ZdecrVar{lives;x}", "ERR"),
            ("ZincrUserVar{coins;10;111111111111111111}", "10"),
            ("ZincrUserVar{coins;5;111111111111111111}", "15"),
            ("ZincrUserVar{coins;1}", "1"),
            ("ZincrUserVar{coins;1;abc}", "ERR"),
            ("ZincrUserVar{}", "ERR"),
            ("ZdecrUserVar{coins;3;111111111111111111}", "12"),
            ("ZdecrUserVar{coins;x}", "ERR"),
            ("ZtransferVar{coins;111111111111111111;222222222222222222;5}", "{\"from\":\"7\",\"to\":\"5\"}"),
            ("ZtransferVar{coins;111111111111111111;222222222222222222;500}", "ERR"),
            ("ZtransferVar{coins;111111111111111111;222222222222222222;-1}", "ERR"),
            ("ZtransferVar{coins;111111111111111111;111111111111111111;1}", "ERR"),
            ("ZtransferVar{coins;x;222222222222222222;1}", "ERR"),
            ("ZtransferVar{coins;111111111111111111;222222222222222222}", "ERR"),
            ("ZsetVar{va;1}", ""),
            ("ZsetVar{vb;2}", ""),
            ("ZcopyVar{va;vc}", ""),
            ("ZgetVar{vc}", "1"),
            ("ZcopyVar{nothere;vd}", "ERR"),
            ("ZcopyVar{va}", "ERR"),
            ("ZrenameVar{vc;vd}", ""),
            ("ZgetVar{vd}", "1"),
            ("ZgetVar{vc}", ""),
            ("ZrenameVar{vd;va}", "ERR"),
            ("ZrenameVar{nothere;ve}", "ERR"),
            ("ZswapVars{va;vb}", ""),
            ("ZgetVar{va}", "2"),
            ("ZgetVar{vb}", "1"),
            ("ZswapVars{va}", "ERR"),
            ("ZsetUserVar{note;hi;333333333333333333}", ""),
            ("ZuserVarList{333333333333333333}", "{\"note\":\"hi\"}"),
            ("ZuserVarList{444444444444444444}", "{}"),
            ("ZuserVarList{abc}", "ERR"),
            ("ZsetServerVar{motd;hello}", ""),
            ("ZserverVarList", "{\"motd\":\"hello\"}"),
            ("ZsetUserVar{badge;gold;111111111111111111}", ""),
            ("ZsetUserVar{badge;gold;222222222222222222}", ""),
            ("ZuserVarCount{badge}", "2"),
            ("ZuserVarCount{unusedvar}", "0"),
            ("ZuserVarCount{}", "ERR"),
            ("ZvarExpire{hits;1h}", ""),
            ("ZvarExpire{hits;1h;user}", ""),
            ("ZvarExpire{hits;1h;server}", ""),
            ("ZvarExpire{hits;soon}", "ERR"),
            ("ZvarExpire{hits;1h;planet}", "ERR"),
            ("ZvarExpire{hits}", "ERR"),
            ("ZscheduleCount", "OK"),
            ("ZscheduleEvery{rs1;1d}", ""),
            ("ZscheduleInfo{rs1}", "PRE:{\"channelID\":"),
            ("ZscheduleInfo{rs-missing}", "ERR"),
            ("ZscheduleInfo{}", "ERR"),
            ("ZscheduleRunNow{rs1}", ""),
            ("ZscheduleRunNow{rs-missing}", "ERR"),
            ("ZschedulePause{rs1}", ""),
            ("ZscheduleRunNow{rs1}", "ERR"),
            ("ZscheduleResume{rs1}", ""),
            ("ZscheduleReschedule{rs1;2d}", ""),
            ("ZscheduleReschedule{rs1;10s}", "ERR"),
            ("ZscheduleReschedule{rs1;soon}", "ERR"),
            ("ZscheduleReschedule{rs-missing;1h}", "ERR"),
            ("ZscheduleCron{rs2;0 9 * * *}", ""),
            ("ZscheduleReschedule{rs2;30 10 * * *}", ""),
            ("ZscheduleNext{rs2;%H:%M}", "10:30"),
            ("ZscheduleReschedule{rs2;bad}", "ERR"),
            ("ZscheduleOnce{rs3;2h}", ""),
            ("ZscheduleReschedule{rs3;1}", "ERR"),
            ("ZscheduleReschedule{rs3;5h}", ""),
            ("ZentitlementList{abc}", "ERR"),
            ("ZentitlementList{123456789012345678}", "ERR"),
            ("ZskuName{abc}", "ERR"),
            ("ZskuName{}", "ERR"),
            ("ZskuName{123456789012345678}", "ERR"),
            ("ZsubscriptionStatus{abc}", "ERR"),
            ("ZsubscriptionStatus{}", "ERR"),
            ("ZsubscriptionStatus{123456789012345678;x}", "ERR"),
            ("ZsubscriptionStatus{123456789012345678}", "ERR"),
            ("ZcreateTestEntitlement{abc;1}", "ERR"),
            ("ZcreateTestEntitlement{123456789012345678}", "ERR"),
            ("ZcreateTestEntitlement{123456789012345678;234567890123456789;team}", "ERR"),
            ("ZcreateTestEntitlement{123456789012345678;234567890123456789}", "ERR"),
            ("ZdeleteTestEntitlement{abc}", "ERR"),
            ("ZdeleteTestEntitlement{}", "ERR"),
            ("ZdeleteTestEntitlement{123456789012345678}", "ERR"),
            ("ZconsumeEntitlement{abc}", "ERR"),
            ("ZconsumeEntitlement{}", "ERR"),
            ("ZconsumeEntitlement{123456789012345678}", "ERR"),
            ("ZpremiumButton{123456789012345678}", ""),
            ("ZpremiumButton{abc}", "ERR"),
            ("ZpremiumButton{}", "ERR"),
        ];
        let path = std::env::temp_dir().join(format!("zbr-variables_schedule_monetization_helpers_work-{}.db", std::process::id()));
        let _ = std::fs::remove_file(&path);
        std::env::set_var("DATABASE_URL", format!("sqlite:{}", path.display()));
        let mut shared = ctx();
        shared.db = Some(Arc::new(crate::db::connect().await));
        let mut failures = Vec::new();
        for (line, want) in cases {
            let context = shared.clone();
            let mut got = String::new();
            for part in line.split('\n') {
                got = run_in(context.clone(), part);
            }
            let good = if want == "OK" {
                !got.starts_with("error:")
            } else if want == "ERR" {
                got.starts_with("error:")
            } else if let Some(prefix) = want.strip_prefix("PRE:") {
                got.starts_with(prefix)
            } else if let Some(options) = want.strip_prefix("ONEOF:") {
                options.split('|').any(|option| option == got)
            } else {
                got == want
            };
            if !good {
                failures.push(format!("{line} => {got:?} (wanted {want:?})"));
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }
}
