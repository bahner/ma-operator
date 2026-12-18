/// ma-agent scheme evaluation context.
///
/// `EvalCtx` wraps Leptos signals and `AppState`, implementing the
/// `ma_zscheme::SchemeCtx` host trait so the ma-zscheme evaluator can
/// access config, transport, and UI in a platform-specific way.
///
/// All evaluator logic (parser, TCO eval loop, builtins) lives in
/// `ma-zscheme`.  This file only contains the host-side glue.
use futures::{channel::oneshot, future::LocalBoxFuture};
use leptos::prelude::{GetUntracked, RwSignal, Update};
use ma_zscheme::{SchemeCtx, SchemeErr, SchemeVal};
use std::{cell::RefCell, rc::Rc};

use crate::{config::OperatorConfig, parser::command, state::AppState};

const UI_BRIDGE_PATH: &str = ".my.ui";
const UI_BRIDGE_ERROR: &str = ".my.ui is operator's read-only UI host ABI, not a config path; the supported verbs are place, presence, presence-clear, remove, and clear. Friendly helpers come from zscheme's operator.zscheme";
const EVENT_ENVELOPE_PATH: &str = ".my.event";
const EVENT_ENVELOPE_ERROR: &str = ".my.event is operator's read-only event envelope ABI, not a config path; the supported leaves are from, to, and message_id";

// Re-exports used by scheme/mod.rs and callers outside this module.
pub use ma_zscheme::host::Ctx;

// ── Evaluation context ─────────────────────────────────────────────────────

/// Metadata for the inbound network event currently being handled.
///
/// Operator exposes these fields read-only to `on-event` through the reserved
/// `.my.event.*` paths. Local events and ordinary command evaluation carry no
/// event context.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventContext {
    pub from: String,
    pub to: String,
    pub message_id: String,
}

/// Host context threaded through every recursive eval call.
pub struct EvalCtx {
    pub state: AppState,
    pub config: RwSignal<OperatorConfig>,
    pub event_context: Option<EventContext>,
}

// ── SchemeCtx implementation ───────────────────────────────────────────────

impl SchemeCtx for EvalCtx {
    // ── Sync ─────────────────────────────────────────────────────────────

    fn eval_dot(&self, cmd: &str) -> Result<SchemeVal, SchemeErr> {
        use crate::parser::command::{parse, Command, DotOp};
        let cfg = self.config.get_untracked();
        match parse(cmd, &cfg) {
            Err(e) => Err(SchemeErr::MaError(e)),
            Ok(Command::LocalCrud { path, op, args }) => {
                if path == EVENT_ENVELOPE_PATH || path.starts_with(".my.event.") {
                    return self.handle_event_envelope(&path, &op);
                }
                if path == UI_BRIDGE_PATH {
                    return match op {
                        DotOp::Meta(verb) => self.handle_ui_verb(&verb, &args),
                        _ => Err(SchemeErr::MaError(UI_BRIDGE_ERROR.to_string())),
                    };
                }
                if path.starts_with(".my.ui.") {
                    return Err(SchemeErr::MaError(UI_BRIDGE_ERROR.to_string()));
                }
                match op {
                    DotOp::Get => {
                        if let Some(val) = cfg.get(&path) {
                            Ok(SchemeVal::Str(val.to_string()))
                        } else {
                            let pairs = cfg.list(&path);
                            if pairs.is_empty() {
                                Err(SchemeErr::MaError(format!("no value at {path}")))
                            } else {
                                Ok(SchemeVal::List(
                                    pairs
                                        .into_iter()
                                        .map(|(k, _)| SchemeVal::Str(k.to_string()))
                                        .collect(),
                                ))
                            }
                        }
                    }
                    DotOp::Set(val) => {
                        self.config.update(|c| c.set(&path, &val));
                        self.refresh_focus(&path);
                        Ok(SchemeVal::Nil)
                    }
                    DotOp::Delete => {
                        self.config.update(|c| {
                            c.delete_subtree(&path);
                        });
                        self.refresh_focus(&path);
                        Ok(SchemeVal::Nil)
                    }
                    // Side-effect verbs are queued back to the terminal input.
                    DotOp::Meta(_) => {
                        self.state
                            .input_queue
                            .update(|q| q.push_back(cmd.to_string()));
                        Ok(SchemeVal::Nil)
                    }
                }
            }
            Ok(_) => Err(SchemeErr::MaError(format!(
                "expected a local .my or .ma.ctx path, got: {cmd}"
            ))),
        }
    }

    fn display_output(&self, text: &str) {
        self.state.push_system(text);
    }

    fn resolve_target(&self, raw: &str) -> Result<String, String> {
        command::resolve_target(raw, &self.config.get_untracked())
    }

    fn register_reply_sender(
        &self,
        msg_id: String,
        sender: oneshot::Sender<Result<SchemeVal, String>>,
    ) {
        self.state.register_scheme_sender(msg_id, sender);
    }

    fn random_bytes(&self, len: usize) -> Result<Vec<u8>, String> {
        let mut bytes = vec![0; len];
        getrandom::fill(&mut bytes).map_err(|error| error.to_string())?;
        Ok(bytes)
    }

    fn epoch(&self) -> Result<i64, String> {
        Ok((js_sys::Date::now() / 1000.0) as i64)
    }

    // ── Async ─────────────────────────────────────────────────────────────

    fn fetch_path<'a>(&'a self, path: &'a str) -> LocalBoxFuture<'a, Result<String, String>> {
        let path = path.to_string();
        Box::pin(async move { crate::http::fetch_path_text(&path).await })
    }

    fn fetch_bytes<'a>(&'a self, path: &'a str) -> LocalBoxFuture<'a, Result<Vec<u8>, String>> {
        let path = path.to_string();
        Box::pin(async move { crate::http::fetch_path_bytes(&path).await })
    }

    fn sign<'a>(&'a self, value: &'a SchemeVal) -> LocalBoxFuture<'a, Result<Vec<u8>, String>> {
        Box::pin(async move { crate::cose::sign(value) })
    }

    fn verify<'a>(
        &'a self,
        signed: &'a [u8],
    ) -> LocalBoxFuture<'a, Result<ma_zscheme::VerifiedCose, String>> {
        Box::pin(async move { crate::cose::verify(signed).await })
    }

    fn resolve_ipns<'a>(&'a self, path: &'a str) -> LocalBoxFuture<'a, Result<String, String>> {
        let resolver = crate::state::SESSION_IPNS_RESOLVER.with(|slot| slot.borrow().clone());
        let path = path.to_string();
        Box::pin(async move {
            let resolver = resolver.ok_or_else(|| "IPFS resolver is not connected".to_string())?;
            resolver
                .resolve_ipns_path(&path)
                .await
                .map_err(|error| error.to_string())
        })
    }

    fn eval_actor<'a>(
        &'a self,
        command: &'a str,
    ) -> LocalBoxFuture<'a, Result<SchemeVal, SchemeErr>> {
        Box::pin(async move {
            use crate::parser::command::{parse, Command};
            let effective = if command.starts_with('@') || command.starts_with("did:") {
                command.to_string()
            } else {
                format!("@{command}")
            };
            let cfg = self.config.get_untracked();
            let parsed = parse(&effective, &cfg).map_err(SchemeErr::MaError)?;
            let (target, verb, body) = match parsed {
                Command::ActorMessage {
                    target,
                    verb,
                    meta: None,
                    body,
                } => (target, verb, body),
                Command::ActorMessage {
                    meta: Some(meta), ..
                } => {
                    return Err(SchemeErr::MaError(format!(
                        "unsupported local actor meta: !{meta}"
                    )))
                }
                _ => {
                    return Err(SchemeErr::MaError(format!(
                        "expected an actor message, got: {effective}"
                    )))
                }
            };
            let verb_str = verb.unwrap_or_default();
            let scheme_args: Vec<SchemeVal> = body
                .split_whitespace()
                .map(|s| SchemeVal::Str(s.to_string()))
                .collect();
            let (sender, receiver) =
                futures::channel::oneshot::channel::<Result<SchemeVal, String>>();
            let state = self.state.clone();
            let registered_id = Rc::new(RefCell::new(None));
            let registered_id_for_send = registered_id.clone();
            if let Err(error) = crate::transport::send_actor_message_vals_with_msg_id(
                &target,
                &verb_str,
                &scheme_args,
                move |msg_id| {
                    *registered_id_for_send.borrow_mut() = Some(msg_id.clone());
                    state.register_scheme_sender(msg_id, sender);
                },
            )
            .await
            {
                if let Some(msg_id) = registered_id.borrow_mut().take() {
                    self.state.take_scheme_sender(&msg_id);
                }
                return Err(SchemeErr::MaError(error));
            }
            match receiver.await {
                Ok(Ok(val)) => Ok(val),
                Ok(Err(e)) => Err(SchemeErr::MaError(e)),
                Err(_) => Err(SchemeErr::MaError("reply channel cancelled".to_string())),
            }
        })
    }

    fn eval_actor_with_vals<'a>(
        &'a self,
        actor: &'a str,
        args: &'a [SchemeVal],
    ) -> LocalBoxFuture<'a, Result<SchemeVal, SchemeErr>> {
        Box::pin(async move {
            use crate::parser::command::{parse, Command};
            let effective = if actor.starts_with('@') || actor.starts_with("did:") {
                actor.to_string()
            } else {
                format!("@{actor}")
            };
            let cfg = self.config.get_untracked();
            let parsed = parse(&effective, &cfg).map_err(SchemeErr::MaError)?;
            let (target, verb) = match parsed {
                Command::ActorMessage { target, verb, .. } => (target, verb),
                _ => return Err(SchemeErr::MaError(format!("expected actor: {effective}"))),
            };
            let verb_str = verb.unwrap_or_default();
            let (sender, receiver) =
                futures::channel::oneshot::channel::<Result<SchemeVal, String>>();
            let state = self.state.clone();
            let registered_id = Rc::new(RefCell::new(None));
            let registered_id_for_send = registered_id.clone();
            if let Err(error) = crate::transport::send_actor_message_vals_with_msg_id(
                &target,
                &verb_str,
                args,
                move |msg_id| {
                    *registered_id_for_send.borrow_mut() = Some(msg_id.clone());
                    state.register_scheme_sender(msg_id, sender);
                },
            )
            .await
            {
                if let Some(msg_id) = registered_id.borrow_mut().take() {
                    self.state.take_scheme_sender(&msg_id);
                }
                return Err(SchemeErr::MaError(error));
            }
            match receiver.await {
                Ok(Ok(val)) => Ok(val),
                Ok(Err(e)) => Err(SchemeErr::MaError(e)),
                Err(_) => Err(SchemeErr::MaError("reply channel cancelled".to_string())),
            }
        })
    }

    fn send_actor<'a>(
        &'a self,
        target: &'a str,
        verb: &'a str,
        args: &'a [SchemeVal],
    ) -> LocalBoxFuture<'a, Result<String, String>> {
        let target = target.to_string();
        let verb = verb.to_string();
        let args: Vec<SchemeVal> = args.to_vec();
        Box::pin(
            async move { crate::transport::send_actor_message_vals(&target, &verb, &args).await },
        )
    }

    fn send_text<'a>(
        &'a self,
        target: &'a str,
        body: &'a str,
    ) -> LocalBoxFuture<'a, Result<String, String>> {
        let target = target.to_string();
        let body = body.to_string();
        Box::pin(async move { crate::transport::send_text(&target, &body).await })
    }
}

impl EvalCtx {
    fn refresh_focus(&self, path: &str) {
        if path.starts_with(".my.ctx") {
            if path == ".my.ctx.room" || path == ".my.ctx" {
                self.state.clear_ui_view();
            }
            crate::eval::apply_ctx_focus(&self.config.get_untracked(), &self.state);
        }
    }

    /// Resolve the read-only `.my.event.*` host ABI. The envelope exists only
    /// while `on-event` is handling a network event.
    fn handle_event_envelope(
        &self,
        path: &str,
        op: &crate::parser::command::DotOp,
    ) -> Result<SchemeVal, SchemeErr> {
        let leaf = match op {
            crate::parser::command::DotOp::Get => path.strip_prefix(".my.event."),
            _ => None,
        };
        let Some(leaf) = leaf else {
            return Err(SchemeErr::MaError(EVENT_ENVELOPE_ERROR.to_string()));
        };
        let leaf = match leaf {
            "from" | "to" | "message_id" => leaf,
            _ => return Err(SchemeErr::MaError(EVENT_ENVELOPE_ERROR.to_string())),
        };
        let Some(event) = self.event_context.as_ref() else {
            return Err(SchemeErr::MaError(format!(
                "{path} is only available while handling a network event; {EVENT_ENVELOPE_ERROR}"
            )));
        };
        let value = match leaf {
            "from" => &event.from,
            "to" => &event.to,
            "message_id" => &event.message_id,
            _ => unreachable!("event leaf was validated above"),
        };
        Ok(SchemeVal::Str(value.clone()))
    }

    /// Apply one `.my.ui!verb` host ABI call.  These verbs only update
    /// ephemeral session signals; they never touch `OperatorConfig`.
    fn handle_ui_verb(&self, verb: &str, args: &[String]) -> Result<SchemeVal, SchemeErr> {
        match verb {
            "place" => {
                ui_expect_arity("place", args, 2)?;
                self.state
                    .set_place_view(args[0].as_str(), args[1].as_str());
                Ok(SchemeVal::Nil)
            }
            "presence" => {
                ui_expect_arity("presence", args, 3)?;
                if args[0].trim().is_empty() {
                    return Err(SchemeErr::MaError(
                        ".my.ui!presence is operator's UI host ABI and requires a non-empty actor; friendly helpers come from zscheme's operator.zscheme".to_string(),
                    ));
                }
                self.state.upsert_presence(
                    args[0].as_str(),
                    args[1].as_str(),
                    args[2].as_str(),
                );
                Ok(SchemeVal::Nil)
            }
            "presence-clear" => {
                ui_expect_arity("presence-clear", args, 0)?;
                self.state.clear_presence();
                Ok(SchemeVal::Nil)
            }
            "remove" => {
                ui_expect_arity("remove", args, 1)?;
                self.state.remove_presence(args[0].as_str());
                Ok(SchemeVal::Nil)
            }
            "clear" => {
                ui_expect_arity("clear", args, 0)?;
                self.state.clear_ui_view();
                Ok(SchemeVal::Nil)
            }
            unknown => Err(SchemeErr::MaError(format!(
                "unknown .my.ui verb ‘{unknown}’; operator's UI host ABI supports place, presence, presence-clear, remove, and clear. Friendly helpers come from zscheme's operator.zscheme"
            ))),
        }
    }
}

fn ui_expect_arity(verb: &str, args: &[String], expected: usize) -> Result<(), SchemeErr> {
    if args.len() == expected {
        Ok(())
    } else {
        Err(SchemeErr::MaError(format!(
            ".my.ui!{verb} is operator's UI host ABI and expects {expected} argument(s), got {}; friendly helpers come from zscheme's operator.zscheme",
            args.len()
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use leptos::prelude::{GetUntracked, Owner};

    fn ui_abi_context() -> (Owner, EvalCtx) {
        let owner = Owner::new();
        crate::scheme::init_session_env();
        (
            owner,
            EvalCtx {
                state: AppState::new(),
                config: RwSignal::new(OperatorConfig::default()),
                event_context: None,
            },
        )
    }

    #[test]
    fn ui_host_abi_place_accepts_shell_quoted_arguments() {
        let (_owner, ctx) = ui_abi_context();

        let value = futures::executor::block_on(crate::scheme::eval_standalone(
            "(#.my.ui!place (shell-quote \"Garden\") (shell-quote \"A quiet place\"))",
            &ctx.state,
            ctx.config,
        ))
        .expect("UI host ABI expression evaluates")
        .expect("UI host ABI expression is standalone");

        assert!(matches!(value, SchemeVal::Nil));
        assert_eq!(
            ctx.state.place_view.get_untracked(),
            Some(crate::state::PlaceView {
                name: "Garden".to_string(),
                description: "A quiet place".to_string(),
            })
        );
    }

    #[test]
    fn ui_host_abi_place_preserves_empty_arguments() {
        let (_owner, ctx) = ui_abi_context();

        futures::executor::block_on(crate::scheme::eval_standalone(
            "(#.my.ui!place (shell-quote \"\") (shell-quote \"only description\"))",
            &ctx.state,
            ctx.config,
        ))
        .expect("UI host ABI expression evaluates")
        .expect("UI host ABI expression is standalone");

        assert_eq!(
            ctx.state.place_view.get_untracked(),
            Some(crate::state::PlaceView {
                name: String::new(),
                description: "only description".to_string(),
            })
        );
    }

    #[test]
    fn ui_host_abi_presence_accepts_three_arguments() {
        let (_owner, ctx) = ui_abi_context();

        futures::executor::block_on(crate::scheme::eval_standalone(
            "(#.my.ui!presence (shell-quote \"did:ma:alice\") (shell-quote \"Alice\") (shell-quote \"alice\"))",
            &ctx.state,
            ctx.config,
        ))
        .expect("UI host ABI expression evaluates")
        .expect("UI host ABI expression is standalone");

        let entries = ctx.state.presence_entries.get_untracked();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].actor, "did:ma:alice");
        assert_eq!(entries[0].name, "Alice");
        assert_eq!(entries[0].nick, "alice");
    }

    #[test]
    fn ui_host_abi_rejects_wrong_arity_with_helper_hint() {
        let (_owner, ctx) = ui_abi_context();

        let error = futures::executor::block_on(crate::scheme::eval_standalone(
            "(#.my.ui!place (shell-quote \"Garden\"))",
            &ctx.state,
            ctx.config,
        ))
        .expect_err("wrong arity is rejected");

        assert!(error.contains("operator's UI host ABI"));
        assert!(error.contains("operator.zscheme"));
    }

    #[test]
    fn scheme_ctx_setter_updates_focus_prompt_location() {
        let mut cfg = OperatorConfig::default();
        cfg.set(".my.ctx.runtime", "did:ma:k51runtime");
        cfg.set(".my.ctx.nick", "avatar");
        cfg.set(".my.aliases.ma", "did:ma:k51runtime");
        cfg.set(".my.ctx.room", "did:ma:k51runtime#garden");
        let ctx = EvalCtx {
            state: AppState::new(),
            config: RwSignal::new(cfg),
            event_context: None,
        };
        crate::eval::apply_ctx_focus(&ctx.config.get_untracked(), &ctx.state);

        ctx.eval_dot(".my.ctx.room: did:ma:k51runtime#house")
            .unwrap();

        assert_eq!(
            ctx.state.focus_actor.get_untracked().unwrap().prompt,
            "avatar@ma#house"
        );
    }

    #[test]
    fn scheme_ctx_delete_updates_focus_prompt_nick() {
        let mut cfg = OperatorConfig::default();
        cfg.set(".my.ctx.runtime", "did:ma:k51runtime");
        cfg.set(".my.ctx.room", "did:ma:k51runtime#garden");
        cfg.set(".my.ctx.nick", "avatar");
        cfg.set(".my.aliases.ma", "did:ma:k51runtime");
        let ctx = EvalCtx {
            state: AppState::new(),
            config: RwSignal::new(cfg),
            event_context: None,
        };
        crate::eval::apply_ctx_focus(&ctx.config.get_untracked(), &ctx.state);

        ctx.eval_dot(".my.ctx.nick:").unwrap();

        assert_eq!(
            ctx.state.focus_actor.get_untracked().unwrap().prompt,
            "@ma#garden"
        );
    }

    #[test]
    fn event_envelope_resolves_only_inside_an_event_context() {
        let ctx = EvalCtx {
            state: AppState::new(),
            config: RwSignal::new(OperatorConfig::default()),
            event_context: Some(EventContext {
                from: "did:ma:alice#room".to_string(),
                to: "did:ma:self".to_string(),
                message_id: "msg-1".to_string(),
            }),
        };

        assert!(matches!(
            ctx.eval_dot(".my.event.from").unwrap(),
            SchemeVal::Str(ref value) if value == "did:ma:alice#room"
        ));
        assert!(matches!(
            ctx.eval_dot(".my.event.to").unwrap(),
            SchemeVal::Str(ref value) if value == "did:ma:self"
        ));
        assert!(matches!(
            ctx.eval_dot(".my.event.message_id").unwrap(),
            SchemeVal::Str(ref value) if value == "msg-1"
        ));

        let outside = EvalCtx {
            state: AppState::new(),
            config: RwSignal::new(OperatorConfig::default()),
            event_context: None,
        };
        for path in [".my.event.from", ".my.event.to", ".my.event.message_id"] {
            let error = outside
                .eval_dot(path)
                .expect_err("event envelope is unavailable outside an event");
            assert!(
                error.to_string().contains("network event"),
                "{path}: {error}"
            );
        }
    }

    #[test]
    fn event_envelope_rejects_writes_and_unknown_leaves() {
        let ctx = EvalCtx {
            state: AppState::new(),
            config: RwSignal::new(OperatorConfig::default()),
            event_context: Some(EventContext {
                from: "did:ma:alice".to_string(),
                to: "did:ma:self".to_string(),
                message_id: "msg-1".to_string(),
            }),
        };

        for cmd in [
            ".my.event.from: did:ma:mallory",
            ".my.event.to:",
            ".my.event!place a b",
            ".my.event.unknown",
            ".my.event",
        ] {
            let error = ctx.eval_dot(cmd).expect_err("event envelope is read-only");
            assert!(
                error
                    .to_string()
                    .contains("operator's read-only event envelope ABI"),
                "{cmd}: {error}"
            );
        }
        assert!(ctx.config.get_untracked().get(".my.event.from").is_none());
    }
}
