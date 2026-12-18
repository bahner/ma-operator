/// Embedded Scheme evaluator for the ma terminal — wired to ma-zscheme.
pub mod eval;
pub mod parser;
pub mod value;

pub use eval::{Ctx, EvalCtx, EventContext};
pub use ma_zscheme::{Env, SchemeVal};

use crate::{config::OperatorConfig, state::AppState};
use leptos::prelude::RwSignal;
use std::rc::Rc;

// ── Session environment (delegated to ma-zscheme) ──────────────────────────

pub fn init_session_env() {
    ma_zscheme::init_session_env();
}
pub fn reset_session_env() {
    ma_zscheme::reset_session_env();
}
pub(crate) fn get_env() -> Env {
    ma_zscheme::get_env()
}

pub(crate) fn has_event_handler() -> bool {
    matches!(get_env().get("on-event"), Some(SchemeVal::Lambda { .. }))
}

/// Local zscheme event emitted after operator commits a room entry.
pub(crate) const OPERATOR_ROOM_EVENT: &str = ":operator-room";

/// Deliver a local (non-network) event to the active `on-event` handler.
///
/// The active zscheme decides what to do with it. Operator only reports that
/// its room focus changed; it does not fetch or interpret room state itself.
pub(crate) fn dispatch_local_event(
    event: &str,
    args: Vec<SchemeVal>,
    state: &AppState,
    config: RwSignal<OperatorConfig>,
) {
    if !has_event_handler() {
        return;
    }
    let event = event.to_string();
    let state = state.clone();
    wasm_bindgen_futures::spawn_local(async move {
        if let Err(error) = call_event(&event, args, &state, config).await {
            state.push_error(format!("event {event}: {error}"));
        }
    });
}

/// Invoke the local event entry point with decoded, typed event data.
///
/// Event values are placed in a child environment and referenced by a fixed
/// AST. They are never serialised into or parsed from Scheme source.
pub async fn call_event(
    event: &str,
    args: Vec<SchemeVal>,
    state: &AppState,
    config: RwSignal<OperatorConfig>,
) -> Result<SchemeVal, String> {
    call_event_with_context(event, args, state, config, None).await
}

/// Invoke `on-event` with an optional network-event envelope exposed through
/// the reserved `.my.event.*` read-only paths.
pub(crate) async fn call_event_with_context(
    event: &str,
    args: Vec<SchemeVal>,
    state: &AppState,
    config: RwSignal<OperatorConfig>,
    event_context: Option<EventContext>,
) -> Result<SchemeVal, String> {
    let env = Env::extend(&get_env());
    env.define("__ma_event_args", SchemeVal::List(args));
    let expr = parser::SchemeExpr::List(vec![
        parser::SchemeExpr::Atom("on-event".to_string()),
        parser::SchemeExpr::Str(event.to_string()),
        parser::SchemeExpr::Atom("__ma_event_args".to_string()),
    ]);
    let ctx: Ctx = Rc::new(EvalCtx {
        state: state.clone(),
        config,
        event_context,
    });
    ma_zscheme::eval::eval(expr, env, ctx)
        .await
        .map_err(|error| error.to_string())
}

/// Reserved map key marking an `on-event` return value as a correlated term
/// reply.
pub(crate) const REPLY_MARKER_KEY: &str = "__ma_reply";

/// A correlated term reply requested by an `on-event` return value.
#[derive(Debug, Clone)]
pub(crate) enum TermReply {
    /// Bare `:ok`, or `[":ok", value]` when a payload is present.
    Ok(Option<SchemeVal>),
    /// Bare `:error`, or `[":error", reason]` when a reason is present.
    Error(Option<SchemeVal>),
}

/// Decode the reserved reply marker from an `on-event` return value.
///
/// Only the tagged map form requests a reply; ordinary values and maps return
/// `None` so the event sends nothing.
pub(crate) fn decode_reply_marker(value: &SchemeVal) -> Option<TermReply> {
    let SchemeVal::Map(map) = value else {
        return None;
    };
    match map.get(REPLY_MARKER_KEY) {
        Some(SchemeVal::Str(tag)) if tag == ":ok" => Some(TermReply::Ok(map.get("value").cloned())),
        Some(SchemeVal::Str(tag)) if tag == ":error" => {
            Some(TermReply::Error(map.get("reason").cloned()))
        }
        _ => None,
    }
}

impl TermReply {
    /// Encode this reply as the CBOR term value placed on the wire.
    pub(crate) fn to_cbor(&self) -> ciborium::Value {
        use ciborium::Value as V;
        match self {
            TermReply::Ok(None) => V::Text(":ok".to_string()),
            TermReply::Ok(Some(value)) => V::Array(vec![
                V::Text(":ok".to_string()),
                crate::transport::connection::scheme_val_to_cbor(value),
            ]),
            TermReply::Error(None) => V::Text(":error".to_string()),
            TermReply::Error(Some(reason)) => V::Array(vec![
                V::Text(":error".to_string()),
                crate::transport::connection::scheme_val_to_cbor(reason),
            ]),
        }
    }
}

// ── Command-line expansion ─────────────────────────────────────────────────

pub fn needs_expansion(line: &str) -> bool {
    let line = parser::strip_comments(line);
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for ch in line.chars() {
        if escaped {
            escaped = false;
            continue;
        }
        if ch == '\\' && quote.is_some() {
            escaped = true;
            continue;
        }
        if let Some(q) = quote {
            if ch == q {
                quote = None;
            }
            continue;
        }
        if ch == '"' || ch == '\'' {
            quote = Some(ch);
            continue;
        }
        if ch == '(' {
            return true;
        }
    }
    false
}

pub(crate) fn has_incomplete_expression(line: &str) -> bool {
    let line = parser::strip_comments(line);
    let chars: Vec<char> = line.chars().collect();
    let mut pos = 0;
    let mut quote: Option<char> = None;
    let mut escaped = false;
    while pos < chars.len() {
        let ch = chars[pos];
        if escaped {
            escaped = false;
            pos += 1;
            continue;
        }
        if ch == '\\' && quote.is_some() {
            escaped = true;
            pos += 1;
            continue;
        }
        if let Some(q) = quote {
            if ch == q {
                quote = None;
            }
            pos += 1;
            continue;
        }
        if ch == '"' || ch == '\'' {
            quote = Some(ch);
            pos += 1;
            continue;
        }
        if ch == '(' {
            let Some((end, _)) = find_balanced_paren(&chars, pos) else {
                return true;
            };
            pos = end + 1;
            continue;
        }
        pos += 1;
    }
    false
}

pub async fn expand(
    line: &str,
    state: &AppState,
    config: RwSignal<OperatorConfig>,
) -> Result<String, String> {
    let ctx: Ctx = Rc::new(EvalCtx {
        state: state.clone(),
        config,
        event_context: None,
    });
    let env = get_env();
    let line = parser::strip_comments(line);
    let chars: Vec<char> = line.chars().collect();
    let mut result = String::new();
    let mut pos = 0;
    let mut quote: Option<char> = None;
    let mut escaped = false;
    while pos < chars.len() {
        let ch = chars[pos];
        if escaped {
            result.push(ch);
            escaped = false;
            pos += 1;
            continue;
        }
        if ch == '\\' && quote.is_some() {
            result.push(ch);
            escaped = true;
            pos += 1;
            continue;
        }
        if let Some(q) = quote {
            result.push(ch);
            if ch == q {
                quote = None;
            }
            pos += 1;
            continue;
        }
        if ch == '"' || ch == '\'' {
            quote = Some(ch);
            result.push(ch);
            pos += 1;
            continue;
        }
        if ch == '(' {
            let (end, span) = find_balanced_paren(&chars, pos)
                .ok_or_else(|| format!("unmatched '(' at column {}", pos + 1))?;
            let val = eval_span(&span, env.clone(), ctx.clone()).await?;
            result.push_str(&val.to_splice()?);
            pos = end + 1;
        } else {
            result.push(ch);
            pos += 1;
        }
    }
    Ok(result)
}

/// Split already-expanded shorthand text into words for `call_shorthand`.
///
/// A `"..."` span (escape-aware, `\"` for a literal quote) collapses to one
/// token flagged as quoted; every other run of non-whitespace characters is
/// one unquoted token. Bare `'` has no special meaning here — unlike Scheme
/// source, shorthand words are never parsed, so an apostrophe in ordinary
/// text (e.g. "don't") must not be mistaken for a quote delimiter.
pub(crate) fn split_words(line: &str) -> Vec<(String, bool)> {
    let mut words = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    let mut in_quotes = false;
    let mut escaped = false;
    let mut has_token = false;

    for ch in line.chars() {
        if escaped {
            current.push(ch);
            escaped = false;
            has_token = true;
            continue;
        }
        if ch == '\\' && in_quotes {
            escaped = true;
            continue;
        }
        if ch == '"' {
            if in_quotes {
                in_quotes = false;
            } else {
                in_quotes = true;
                quoted = true;
            }
            has_token = true;
            continue;
        }
        if in_quotes {
            current.push(ch);
            continue;
        }
        if ch.is_whitespace() {
            if has_token {
                words.push((std::mem::take(&mut current), quoted));
                quoted = false;
                has_token = false;
            }
            continue;
        }
        current.push(ch);
        has_token = true;
    }
    if has_token {
        words.push((current, quoted));
    }
    words
}

/// Convert one word from `split_words` into the literal `SchemeVal` it
/// stands for — never a symbol lookup. A quoted word is always a plain
/// string; an unquoted word gets the same literal recognition `eval_atom`
/// gives real Scheme atoms (numbers, `#t`/`#f`, `nil`/`()`), falling back to
/// a plain string (which also covers `#`-prefixed fragment atoms as-is).
fn shorthand_arg_val(word: String, was_quoted: bool) -> SchemeVal {
    if was_quoted {
        return SchemeVal::Str(word);
    }
    if let Ok(n) = word.parse::<i64>() {
        return SchemeVal::Int(n);
    }
    if let Ok(f) = word.parse::<f64>() {
        return SchemeVal::Float(f);
    }
    match word.as_str() {
        "#t" | "true" => SchemeVal::Bool(true),
        "#f" | "false" => SchemeVal::Bool(false),
        "nil" | "()" => SchemeVal::Nil,
        _ => SchemeVal::Str(word),
    }
}

/// Call a focus-shorthand command directly: `head` is the Scheme function
/// name, `args` the pre-tokenized remaining words (see `split_words`).
///
/// Argument values are placed in a child environment and referenced by a
/// fixed AST, the same trick `call_event` uses — words are never re-parsed
/// or re-serialised as Scheme source, so none of them need quoting to avoid
/// being looked up as a symbol.
pub async fn call_shorthand(
    head: &str,
    args: Vec<(String, bool)>,
    state: &AppState,
    config: RwSignal<OperatorConfig>,
) -> Result<SchemeVal, String> {
    let env = Env::extend(&get_env());
    let mut call = vec![parser::SchemeExpr::Atom(head.to_string())];
    for (i, (word, was_quoted)) in args.into_iter().enumerate() {
        let name = format!("__ma_arg_{i}");
        env.define(name.clone(), shorthand_arg_val(word, was_quoted));
        call.push(parser::SchemeExpr::Atom(name));
    }
    let ctx: Ctx = Rc::new(EvalCtx {
        state: state.clone(),
        config,
        event_context: None,
    });
    ma_zscheme::eval::eval(parser::SchemeExpr::List(call), env, ctx)
        .await
        .map_err(|error| error.to_string())
}

/// Evaluate one complete Scheme expression entered as a terminal line.
///
/// Returns `Ok(None)` when the line contains text beyond the expression, so
/// callers can use normal command-line expansion instead.
pub async fn eval_standalone(
    line: &str,
    state: &AppState,
    config: RwSignal<OperatorConfig>,
) -> Result<Option<SchemeVal>, String> {
    let tokens = parser::tokenize(line).map_err(|error| error.to_string())?;
    let (expr, next) = parser::parse_expr(&tokens, 0).map_err(|error| error.to_string())?;
    if next != tokens.len() {
        return Ok(None);
    }
    let ctx: Ctx = Rc::new(EvalCtx {
        state: state.clone(),
        config,
        event_context: None,
    });
    ma_zscheme::eval::eval(expr, get_env(), ctx)
        .await
        .map(Some)
        .map_err(|error| error.to_string())
}

pub async fn call_content(
    content: &str,
    verb: &str,
    args: &[String],
    state: &AppState,
    config: RwSignal<OperatorConfig>,
) -> Result<SchemeVal, String> {
    let env = get_env();
    let ctx: Ctx = Rc::new(EvalCtx {
        state: state.clone(),
        config,
        event_context: None,
    });
    load_content_into_env(content, env.clone(), ctx.clone()).await?;
    eval_span(&build_call_str(verb, args), env, ctx).await
}

/// Evaluate local Scheme source into the current session environment.
///
/// Callers supply only trusted local profile content. This function never
/// resolves a DID, CID, or other remote source on its own.
///
/// Document `!eval` now routes everything through the input queue (one
/// evaluation context), so this whole-program loader remains only as a helper
/// for tests and callers that explicitly want a Scheme program.
#[cfg(test)]
pub(crate) async fn load_content(
    content: &str,
    state: &AppState,
    config: RwSignal<OperatorConfig>,
) -> Result<(), String> {
    let env = get_env();
    let ctx: Ctx = Rc::new(EvalCtx {
        state: state.clone(),
        config,
        event_context: None,
    });
    load_content_into_env(content, env, ctx).await
}

async fn load_content_into_env(content: &str, env: Env, ctx: Ctx) -> Result<(), String> {
    let tokens = parser::tokenize(content).map_err(|e| e.to_string())?;
    let mut pos = 0;
    while pos < tokens.len() {
        let (expr, next) = parser::parse_expr(&tokens, pos).map_err(|e| e.to_string())?;
        ma_zscheme::eval::eval(expr, env.clone(), ctx.clone())
            .await
            .map_err(|e| e.to_string())?;
        pos = next;
    }
    Ok(())
}

fn build_call_str(verb: &str, args: &[String]) -> String {
    if args.is_empty() {
        format!("({verb})")
    } else {
        let q: Vec<String> = args.iter().map(|a| format!("{a:?}")).collect();
        format!("({verb} {})", q.join(" "))
    }
}

fn find_balanced_paren(chars: &[char], start: usize) -> Option<(usize, String)> {
    debug_assert_eq!(chars[start], '(');
    let mut depth: usize = 0;
    let mut in_string = false;
    let mut escaped = false;
    for (i, &ch) in chars.iter().enumerate().skip(start) {
        if escaped {
            escaped = false;
            continue;
        }
        if ch == '\\' && in_string {
            escaped = true;
            continue;
        }
        if in_string {
            if ch == '"' {
                in_string = false;
            }
            continue;
        }
        if ch == '"' {
            in_string = true;
            continue;
        }
        if ch == '(' {
            depth += 1;
        } else if ch == ')' {
            depth -= 1;
            if depth == 0 {
                return Some((i, chars[start..=i].iter().collect()));
            }
        }
    }
    None
}

async fn eval_span(span: &str, env: Env, ctx: Ctx) -> Result<SchemeVal, String> {
    let tokens = parser::tokenize(span).map_err(|e| e.to_string())?;
    let (expr, _) = parser::parse_expr(&tokens, 0).map_err(|e| e.to_string())?;
    ma_zscheme::eval::eval(expr, env, ctx)
        .await
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        config::OperatorConfig,
        state::{AppState, PlaceView, PresenceEntry},
    };
    use futures::executor::block_on;
    use leptos::prelude::{GetUntracked, Owner, RwSignal};

    #[test]
    fn needs_expansion_ignores_single_quoted_parentheses() {
        assert!(!needs_expansion(
            "make thing '(begin (set-prop! \"name\" \"Lamp\"))'"
        ));
    }

    #[test]
    fn needs_expansion_ignores_double_quoted_parentheses() {
        assert!(!needs_expansion("say \"not (scheme)\""));
    }

    #[test]
    fn needs_expansion_detects_unquoted_parentheses() {
        assert!(needs_expansion(
            "make thing (string-append (#.my.things.lamp))"
        ));
    }

    #[test]
    fn find_balanced_paren_ignores_quoted_parentheses() {
        let chars: Vec<char> = "(display \"(not the end)\") tail".chars().collect();
        let (end, span) = find_balanced_paren(&chars, 0).expect("balanced expression");
        assert_eq!(span, "(display \"(not the end)\")");
        assert_eq!(end, span.len() - 1);
    }

    #[test]
    fn find_balanced_paren_treats_apostrophe_as_scheme_quote_prefix() {
        let chars: Vec<char> = "(begin '(define foo \"bar\")) tail".chars().collect();
        let (end, span) = find_balanced_paren(&chars, 0).expect("balanced expression");
        assert_eq!(span, "(begin '(define foo \"bar\"))");
        assert_eq!(end, span.len() - 1);
    }

    #[test]
    fn find_balanced_paren_does_not_require_closing_apostrophe() {
        let chars: Vec<char> = "(foo' shdkjhj) tail".chars().collect();
        let (end, span) = find_balanced_paren(&chars, 0).expect("balanced expression");
        assert_eq!(span, "(foo' shdkjhj)");
        assert_eq!(end, span.len() - 1);
    }

    #[test]
    fn incomplete_expression_ignores_quoted_parentheses() {
        assert!(!has_incomplete_expression(
            "say \"an (unclosed parenthesis\""
        ));
        assert!(has_incomplete_expression("say (string-append \"open\""));
    }

    #[test]
    fn load_content_defines_local_session_functions() {
        let _owner = Owner::new();
        let state = AppState::new();
        let config = RwSignal::new(OperatorConfig::new());
        init_session_env();

        block_on(load_content(
            "(define (avatar-bootstrap) \"ready\")",
            &state,
            config,
        ))
        .expect("local source loads");

        let value = block_on(call_content("", "avatar-bootstrap", &[], &state, config))
            .expect("loaded local function is callable");
        assert!(matches!(value, SchemeVal::Str(ref text) if text == "ready"));
    }

    #[test]
    fn standalone_expression_returns_its_value() {
        let _owner = Owner::new();
        let state = AppState::new();
        let config = RwSignal::new(OperatorConfig::new());
        init_session_env();

        let value = block_on(eval_standalone("(+ 20 22)", &state, config))
            .expect("expression evaluates")
            .expect("line is a standalone expression");
        assert!(matches!(value, SchemeVal::Int(42)));

        assert!(block_on(eval_standalone("say (+ 20 22)", &state, config))
            .expect("non-standalone input parses")
            .is_none());
    }

    #[test]
    fn call_event_passes_network_text_as_a_typed_value() {
        let _owner = Owner::new();
        let state = AppState::new();
        let config = RwSignal::new(OperatorConfig::new());
        init_session_env();

        block_on(load_content(
            "(define (on-event event args) (car args))",
            &state,
            config,
        ))
        .expect("local source loads");

        let value = block_on(call_event(
            ":print",
            vec![SchemeVal::Str("(error \"must not run\")".to_string())],
            &state,
            config,
        ))
        .expect("event handler is callable");
        assert!(matches!(value, SchemeVal::Str(ref text) if text == "(error \"must not run\")"));
    }

    #[test]
    fn call_event_with_context_exposes_the_network_event_envelope() {
        let _owner = Owner::new();
        let state = AppState::new();
        let config = RwSignal::new(OperatorConfig::new());
        init_session_env();

        block_on(load_content(
            "(define (on-event event args) (list (#.my.event.from) (#.my.event.to) (#.my.event.message_id)))",
            &state,
            config,
        ))
        .expect("local source loads");

        let value = block_on(call_event_with_context(
            ":event",
            Vec::new(),
            &state,
            config,
            Some(EventContext {
                from: "did:ma:alice#room".to_string(),
                to: "did:ma:self".to_string(),
                message_id: "msg-1".to_string(),
            }),
        ))
        .expect("event handler is callable");

        let SchemeVal::List(items) = value else {
            panic!("expected a list, got {}", value.display());
        };
        assert_eq!(items.len(), 3);
        assert!(matches!(&items[0], SchemeVal::Str(s) if s == "did:ma:alice#room"));
        assert!(matches!(&items[1], SchemeVal::Str(s) if s == "did:ma:self"));
        assert!(matches!(&items[2], SchemeVal::Str(s) if s == "msg-1"));
    }

    fn reply_map(entries: &[(&str, SchemeVal)]) -> SchemeVal {
        SchemeVal::Map(
            entries
                .iter()
                .map(|(key, value)| ((*key).to_string(), value.clone()))
                .collect(),
        )
    }

    #[test]
    fn reply_marker_encodes_bare_ok_and_bare_error() {
        let ok = reply_map(&[(REPLY_MARKER_KEY, SchemeVal::Str(":ok".to_string()))]);
        let reply = decode_reply_marker(&ok).expect("bare ok marker");
        assert!(matches!(reply, TermReply::Ok(None)));
        assert_eq!(reply.to_cbor(), ciborium::Value::Text(":ok".to_string()));

        let error = reply_map(&[(REPLY_MARKER_KEY, SchemeVal::Str(":error".to_string()))]);
        let reply = decode_reply_marker(&error).expect("bare error marker");
        assert!(matches!(reply, TermReply::Error(None)));
        assert_eq!(reply.to_cbor(), ciborium::Value::Text(":error".to_string()));
    }

    #[test]
    fn reply_marker_encodes_ok_payload_with_structured_value() {
        let payload = SchemeVal::List(vec![
            SchemeVal::Str("items".to_string()),
            SchemeVal::Map(std::collections::BTreeMap::from([(
                "count".to_string(),
                SchemeVal::Int(2),
            )])),
        ]);
        let value = reply_map(&[
            (REPLY_MARKER_KEY, SchemeVal::Str(":ok".to_string())),
            ("value", payload),
        ]);

        let reply = decode_reply_marker(&value).expect("ok marker with payload");
        assert_eq!(
            reply.to_cbor(),
            ciborium::Value::Array(vec![
                ciborium::Value::Text(":ok".to_string()),
                ciborium::Value::Array(vec![
                    ciborium::Value::Text("items".to_string()),
                    ciborium::Value::Map(vec![(
                        ciborium::Value::Text("count".to_string()),
                        ciborium::Value::Integer(ciborium::value::Integer::from(2i64)),
                    )]),
                ]),
            ])
        );
    }

    #[test]
    fn reply_marker_encodes_error_reason() {
        let value = reply_map(&[
            (REPLY_MARKER_KEY, SchemeVal::Str(":error".to_string())),
            ("reason", SchemeVal::Str("unknown thing".to_string())),
        ]);

        let reply = decode_reply_marker(&value).expect("error marker with reason");
        assert_eq!(
            reply.to_cbor(),
            ciborium::Value::Array(vec![
                ciborium::Value::Text(":error".to_string()),
                ciborium::Value::Text("unknown thing".to_string()),
            ])
        );
    }

    #[test]
    fn non_marker_values_request_no_reply() {
        let ordinary_map = reply_map(&[("value", SchemeVal::Str("hello".to_string()))]);
        let unknown_tag = reply_map(&[(REPLY_MARKER_KEY, SchemeVal::Str(":later".to_string()))]);
        let wrong_tag_type = reply_map(&[(REPLY_MARKER_KEY, SchemeVal::Int(1))]);
        for value in [
            SchemeVal::Str(":ok".to_string()),
            SchemeVal::Nil,
            SchemeVal::List(Vec::new()),
            ordinary_map,
            unknown_tag,
            wrong_tag_type,
        ] {
            assert!(decode_reply_marker(&value).is_none());
        }
    }

    #[test]
    fn expand_splices_a_defined_value_with_begin() {
        let _owner = Owner::new();
        let state = AppState::new();
        let config = RwSignal::new(OperatorConfig::new());
        init_session_env();

        block_on(load_content(
            "(define KINDS_CID '/ipfs/bafyexample)",
            &state,
            config,
        ))
        .expect("define loads");

        // A bare `(KINDS_CID)` would be a procedure application and fail; the
        // `begin` wrapper evaluates the variable and returns its value.
        let expanded = block_on(expand("@ma/kinds: (begin KINDS_CID)", &state, config))
            .expect("expansion succeeds");
        assert_eq!(expanded, "@ma/kinds: /ipfs/bafyexample");
    }

    const OPERATOR_ZSCHEME_FIXTURE: &str = r#"
(define (operator-ui-string value)
  (if (string? value) value ""))

(define (ui-place name description)
  (#.my.ui!place
    (shell-quote (operator-ui-string name))
    (shell-quote (operator-ui-string description))))

(define (ui-presence actor name nick)
  (#.my.ui!presence
    (shell-quote (operator-ui-string actor))
    (shell-quote (operator-ui-string name))
    (shell-quote (operator-ui-string nick))))

(define (ui-presence-clear)
  (#.my.ui!presence-clear))

(define (ui-presence-remove actor)
  (#.my.ui!remove (shell-quote (operator-ui-string actor))))

(define (ui-clear)
  (#.my.ui!clear))
"#;

    fn load_ui_fixture(state: &AppState, config: RwSignal<OperatorConfig>) {
        block_on(load_content(OPERATOR_ZSCHEME_FIXTURE, state, config))
            .expect("operator.zscheme fixture loads");
    }

    fn eval_ui(line: &str, state: &AppState, config: RwSignal<OperatorConfig>) {
        block_on(eval_standalone(line, state, config))
            .expect("UI helper evaluates")
            .expect("UI helper is a standalone expression");
    }

    #[test]
    fn init_session_env_does_not_inject_the_operator_zscheme_helpers() {
        init_session_env();

        assert!(get_env().get("ui-place").is_none());
        assert!(get_env().get("ui-presence").is_none());
        assert!(get_env().get("ui-presence-clear").is_none());
        assert!(get_env().get("ui-presence-remove").is_none());
        assert!(get_env().get("ui-clear").is_none());
    }

    #[test]
    fn ui_place_helper_updates_the_place_view() {
        let _owner = Owner::new();
        let state = AppState::new();
        let config = RwSignal::new(OperatorConfig::new());
        init_session_env();
        load_ui_fixture(&state, config);

        eval_ui("(ui-place \"Garden\" \"A quiet place\")", &state, config);

        assert_eq!(
            state.place_view.get_untracked(),
            Some(PlaceView {
                name: "Garden".to_string(),
                description: "A quiet place".to_string(),
            })
        );
    }

    #[test]
    fn ui_place_helper_preserves_empty_fields() {
        let _owner = Owner::new();
        let state = AppState::new();
        let config = RwSignal::new(OperatorConfig::new());
        init_session_env();
        load_ui_fixture(&state, config);

        eval_ui("(ui-place \"\" \"only description\")", &state, config);
        assert_eq!(
            state.place_view.get_untracked(),
            Some(PlaceView {
                name: String::new(),
                description: "only description".to_string(),
            })
        );

        eval_ui("(ui-place \"Garden\" \"\")", &state, config);
        assert_eq!(
            state.place_view.get_untracked(),
            Some(PlaceView {
                name: "Garden".to_string(),
                description: String::new(),
            })
        );
    }

    #[test]
    fn ui_place_helper_tolerates_nil_and_non_string_fields() {
        let _owner = Owner::new();
        let state = AppState::new();
        let config = RwSignal::new(OperatorConfig::new());
        init_session_env();
        load_ui_fixture(&state, config);

        eval_ui("(ui-place nil \"desc\")", &state, config);
        assert_eq!(
            state.place_view.get_untracked(),
            Some(PlaceView {
                name: String::new(),
                description: "desc".to_string(),
            })
        );

        eval_ui("(ui-place 42 \"desc\")", &state, config);
        assert_eq!(
            state.place_view.get_untracked(),
            Some(PlaceView {
                name: String::new(),
                description: "desc".to_string(),
            })
        );
    }

    #[test]
    fn ui_place_helper_round_trips_spaces_apostrophes_at_and_backslashes() {
        let _owner = Owner::new();
        let state = AppState::new();
        let config = RwSignal::new(OperatorConfig::new());
        init_session_env();
        load_ui_fixture(&state, config);

        eval_ui(
            "(ui-place \"C:\\\\tmp\" \"Lars' place @ home\")",
            &state,
            config,
        );

        assert_eq!(
            state.place_view.get_untracked(),
            Some(PlaceView {
                name: r"C:\tmp".to_string(),
                description: "Lars' place @ home".to_string(),
            })
        );
    }

    #[test]
    fn ui_presence_helper_replaces_the_same_actor() {
        let _owner = Owner::new();
        let state = AppState::new();
        let config = RwSignal::new(OperatorConfig::new());
        init_session_env();
        load_ui_fixture(&state, config);

        eval_ui(
            "(ui-presence \"did:ma:alice\" \"Alice\" \"alice\")",
            &state,
            config,
        );
        eval_ui(
            "(ui-presence \"did:ma:alice\" \"Alice\" \"ali\")",
            &state,
            config,
        );

        let entries = state.presence_entries.get_untracked();
        assert_eq!(entries.len(), 1);
        assert_eq!(
            entries[0],
            PresenceEntry {
                actor: "did:ma:alice".to_string(),
                name: "Alice".to_string(),
                nick: "ali".to_string(),
            }
        );
    }

    #[test]
    fn ui_presence_helper_tolerates_nil_name_and_nick() {
        let _owner = Owner::new();
        let state = AppState::new();
        let config = RwSignal::new(OperatorConfig::new());
        init_session_env();
        load_ui_fixture(&state, config);

        eval_ui("(ui-presence \"did:ma:alice\" nil nil)", &state, config);

        let entries = state.presence_entries.get_untracked();
        assert_eq!(entries.len(), 1);
        assert_eq!(
            entries[0],
            PresenceEntry {
                actor: "did:ma:alice".to_string(),
                name: String::new(),
                nick: String::new(),
            }
        );
    }

    #[test]
    fn ui_presence_helper_round_trips_names_with_spaces() {
        let _owner = Owner::new();
        let state = AppState::new();
        let config = RwSignal::new(OperatorConfig::new());
        init_session_env();
        load_ui_fixture(&state, config);

        eval_ui(
            "(ui-presence \"did:ma:bob#workshop\" \"Bob the Builder\" \"bob\")",
            &state,
            config,
        );

        let entries = state.presence_entries.get_untracked();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].actor, "did:ma:bob#workshop");
        assert_eq!(entries[0].name, "Bob the Builder");
    }

    #[test]
    fn ui_presence_clear_helper_empties_presence() {
        let _owner = Owner::new();
        let state = AppState::new();
        let config = RwSignal::new(OperatorConfig::new());
        init_session_env();
        load_ui_fixture(&state, config);

        eval_ui(
            "(ui-presence \"did:ma:alice\" \"Alice\" \"alice\")",
            &state,
            config,
        );
        eval_ui("(ui-presence-clear)", &state, config);

        assert_eq!(state.presence_entries.get_untracked(), Vec::new());
    }

    #[test]
    fn ui_presence_remove_helper_removes_exact_actor() {
        let _owner = Owner::new();
        let state = AppState::new();
        let config = RwSignal::new(OperatorConfig::new());
        init_session_env();
        load_ui_fixture(&state, config);

        eval_ui(
            "(ui-presence \"did:ma:alice\" \"Alice\" \"alice\")",
            &state,
            config,
        );
        eval_ui(
            "(ui-presence \"did:ma:bob\" \"Bob\" \"bob\")",
            &state,
            config,
        );
        eval_ui("(ui-presence-remove \"did:ma:alice\")", &state, config);

        let entries = state.presence_entries.get_untracked();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].actor, "did:ma:bob");
    }

    #[test]
    fn ui_clear_helper_clears_place_and_presence() {
        let _owner = Owner::new();
        let state = AppState::new();
        let config = RwSignal::new(OperatorConfig::new());
        init_session_env();
        load_ui_fixture(&state, config);

        eval_ui("(ui-place \"Garden\" \"A quiet place\")", &state, config);
        eval_ui(
            "(ui-presence \"did:ma:alice\" \"Alice\" \"alice\")",
            &state,
            config,
        );
        eval_ui("(ui-clear)", &state, config);

        assert_eq!(state.place_view.get_untracked(), None);
        assert_eq!(state.presence_entries.get_untracked(), Vec::new());
    }
}
