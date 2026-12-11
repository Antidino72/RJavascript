use anyhow::Context;
use rquickjs::{CaughtError, Context as JsContext, Ctx};

pub(crate) enum GameEvent {
    Start,
    Update(f32),
}

pub(crate) fn dispatch(context: &JsContext, event: GameEvent) -> anyhow::Result<()> {
    let script = match event {
        GameEvent::Start => "globalThis.onStart?.();".to_owned(),
        GameEvent::Update(delta_seconds) => {
            format!("globalThis.onUpdate?.({delta_seconds});")
        }
    };

    context.with(|ctx| {
        let event_result = eval(&ctx, script).context("JavaScript game event failed");
        let poll_result = eval(&ctx, "globalThis.__rsourceCommandPoll();")
            .context("JavaScript command result polling failed");
        event_result?;
        poll_result?;
        Ok(())
    })
}

fn eval(ctx: &Ctx<'_>, source: impl Into<Vec<u8>>) -> anyhow::Result<()> {
    ctx.eval::<(), _>(source)
        .map_err(|error| anyhow::anyhow!("{}", CaughtError::from_error(ctx, error)))
}
