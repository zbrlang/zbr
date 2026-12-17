use crate::ast::Node;
use crate::context::FnMeta;
use crate::types::Command;
use std::collections::{BTreeSet, HashMap};

pub struct Problems {
    pub errors: Vec<String>,
    pub notes: Vec<String>,
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_ascii_alphabetic())
        .filter(|w| !w.is_empty())
}

fn walk(
    node: &Node,
    registry: &HashMap<String, FnMeta>,
    errors: &mut BTreeSet<String>,
    notes: &mut BTreeSet<String>,
) {
    match node {
        Node::FunctionCall { name, args } => {
            let bare = name.trim_start_matches('Z');
            if !crate::functions::RUNTIME_FUNCTIONS.contains(&bare) {
                match registry.get(bare) {
                    Some(meta) => {
                        if args.len() < meta.min_args {
                            errors.insert(format!(
                                "Z{} - too few arguments, expected at least {}, got {}",
                                bare,
                                meta.min_args,
                                args.len()
                            ));
                        } else if args.len() > meta.max_args {
                            errors.insert(format!(
                                "Z{} - too many arguments, expected up to {}, got {}",
                                bare,
                                meta.max_args,
                                args.len()
                            ));
                        }
                    }
                    None => {
                        let hint = crate::functions::suggest(bare, registry)
                            .map(|s| format!(". Did you mean Z{}?", s))
                            .unwrap_or_default();
                        errors.insert(format!("Z{} - unknown function{}", bare, hint));
                    }
                }
            }
            for arg in args {
                walk(arg, registry, errors, notes);
            }
        }
        Node::StringLiteral(text) => {
            for word in words(text) {
                if word.len() >= 4 && registry.get(word).map_or(false, |meta| meta.min_args == 0) {
                    notes.insert(format!(
                        "the text '{}' is not run as a function. Write Z{} to run it",
                        word, word
                    ));
                }
            }
        }
        Node::Concat(parts) => {
            for part in parts {
                walk(part, registry, errors, notes);
            }
        }
    }
}

pub fn check(commands: &HashMap<String, Command>, registry: &HashMap<String, FnMeta>) -> Problems {
    let mut names: Vec<&String> = commands.keys().collect();
    names.sort();

    let mut problems = Problems {
        errors: Vec::new(),
        notes: Vec::new(),
    };
    for name in names {
        let mut errors = BTreeSet::new();
        let mut notes = BTreeSet::new();
        walk(&commands[name].ast, registry, &mut errors, &mut notes);
        problems
            .errors
            .extend(errors.into_iter().map(|e| format!("{}: {}", name, e)));
        problems
            .notes
            .extend(notes.into_iter().map(|n| format!("{}: {}", name, n)));
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    fn problems(line: &str) -> (Vec<String>, Vec<String>) {
        let mut registry = HashMap::new();
        crate::functions::register(&mut registry);
        let ast = crate::parser::parse_line(line, Some(&registry)).expect("line should parse");
        let mut errors = BTreeSet::new();
        let mut notes = BTreeSet::new();
        walk(&ast, &registry, &mut errors, &mut notes);
        (errors.into_iter().collect(), notes.into_iter().collect())
    }

    #[test]
    fn valid_code_has_no_problems() {
        let (errors, notes) = problems("Hello Zusername, you rolled Zrandom{1;6}");
        assert!(
            errors.is_empty() && notes.is_empty(),
            "{errors:?} {notes:?}"
        );
    }

    #[test]
    fn unknown_functions_get_a_hint() {
        let (errors, _) = problems("Zusernmae{}");
        assert_eq!(
            errors,
            vec!["Zusernmae - unknown function. Did you mean Zusername?"]
        );
        let (errors, _) = problems("ZtotallyMadeUp{x}");
        assert_eq!(errors, vec!["ZtotallyMadeUp - unknown function"]);
    }

    #[test]
    fn wrong_argument_counts_are_reported() {
        let (errors, _) = problems("Zrandom{1}");
        assert!(errors[0].contains("too few arguments"), "{errors:?}");
        let (errors, _) = problems("Zrandom{1;2;3;4;5}");
        assert!(errors[0].contains("too many arguments"), "{errors:?}");
    }

    #[test]
    fn errors_inside_arguments_are_found() {
        let (errors, _) = problems("Zif{true;Zbogus{x};ok}");
        assert_eq!(errors, vec!["Zbogus - unknown function"]);
    }

    #[test]
    fn bare_function_names_in_text_are_noted() {
        let (errors, notes) = problems("Pong! ping ms");
        assert!(errors.is_empty());
        assert_eq!(
            notes,
            vec!["the text 'ping' is not run as a function. Write Zping to run it"]
        );
    }
}
