use rquickjs::{Ctx, Function, Object, Result};

use crate::game_command::{GameCommand, GameCommandQueue, GameCommandResult};

pub(crate) fn install<'js>(ctx: Ctx<'js>, queue: GameCommandQueue) -> Result<()> {
    let ops = Object::new(ctx.clone())?;

    let log = Function::new(ctx.clone(), |message: String| {
        println!("[JS] {message}");
    })?;
    ops.set("op_log", log)?;

    let command_queue = queue.clone();
    let set_walk_speed = Function::new(
        ctx.clone(),
        move |request_id: u32, speed: f32| -> Result<()> {
            if !speed.is_finite() || speed <= 0.0 {
                command_queue.push_result(GameCommandResult {
                    request_id,
                    ok: false,
                    value: None,
                    error: Some(
                        "Player walk speed must be a finite number greater than zero".to_owned(),
                    ),
                });
            } else {
                command_queue.push(GameCommand::SetPlayerWalkSpeed { request_id, speed });
            }
            Ok(())
        },
    )?;
    ops.set("op_player_set_walk_speed", set_walk_speed)?;

    let command_queue = queue.clone();
    let set_run_speed = Function::new(
        ctx.clone(),
        move |request_id: u32, speed: f32| -> Result<()> {
            if !speed.is_finite() || speed <= 0.0 {
                command_queue.push_result(GameCommandResult {
                    request_id,
                    ok: false,
                    value: None,
                    error: Some(
                        "Player run speed must be a finite number greater than zero".to_owned(),
                    ),
                });
            } else {
                command_queue.push(GameCommand::SetPlayerRunSpeed { request_id, speed });
            }
            Ok(())
        },
    )?;
    ops.set("op_player_set_run_speed", set_run_speed)?;

    let command_queue = queue.clone();
    let map_load = Function::new(
        ctx.clone(),
        move |request_id: u32, path: String| -> Result<()> {
            if path.trim().is_empty() {
                command_queue.push_result(GameCommandResult {
                    request_id,
                    ok: false,
                    value: None,
                    error: Some("Map path must not be empty".to_owned()),
                });
            } else {
                command_queue.push(GameCommand::LoadMap { request_id, path });
            }
            Ok(())
        },
    )?;
    ops.set("op_map_load", map_load)?;

    let command_queue = queue.clone();
    let map_unload = Function::new(ctx.clone(), move |request_id: u32| {
        command_queue.push(GameCommand::UnloadMap { request_id });
    })?;
    ops.set("op_map_unload", map_unload)?;

    let command_queue = queue.clone();
    let map_current = Function::new(ctx.clone(), move |request_id: u32| {
        command_queue.push(GameCommand::GetCurrentMap { request_id });
    })?;
    ops.set("op_map_current", map_current)?;

    let command_queue = queue.clone();
    let ui_load = Function::new(ctx.clone(), move |request_id: u32, hud_id: String| {
        command_queue.push(GameCommand::LoadHud { request_id, hud_id });
    })?;
    ops.set("op_ui_load", ui_load)?;

    let command_queue = queue.clone();
    let ui_update = Function::new(
        ctx.clone(),
        move |request_id: u32, instance_id: u32, values_json: String| -> Result<()> {
            let values = match serde_json::from_str(&values_json) {
                Ok(values) => values,
                Err(error) => {
                    eprintln!("[HUD] Invalid HUD bindings JSON: {error}");
                    command_queue.push_result(GameCommandResult {
                        request_id,
                        ok: false,
                        value: None,
                        error: Some(format!("Invalid HUD bindings JSON: {error}")),
                    });
                    return Ok(());
                }
            };
            command_queue.push(GameCommand::UpdateHud {
                request_id,
                instance_id,
                values,
            });
            Ok(())
        },
    )?;
    ops.set("op_ui_update", ui_update)?;

    let command_queue = queue.clone();
    let ui_visibility = Function::new(
        ctx.clone(),
        move |request_id: u32, instance_id: u32, visible: bool| {
            command_queue.push(GameCommand::SetHudVisibility {
                request_id,
                instance_id,
                visible,
            });
        },
    )?;
    ops.set("op_ui_visibility", ui_visibility)?;

    let command_queue = queue.clone();
    let ui_unload = Function::new(ctx.clone(), move |request_id: u32, instance_id: u32| {
        command_queue.push(GameCommand::UnloadHud {
            request_id,
            instance_id,
        });
    })?;
    ops.set("op_ui_unload", ui_unload)?;

    let command_poll = Function::new(ctx.clone(), move || queue.take_results_json())?;
    ops.set("op_command_poll", command_poll)?;

    let core = Object::new(ctx.clone())?;
    core.set("ops", ops)?;
    let deno = Object::new(ctx.clone())?;
    deno.set("core", core)?;
    ctx.globals().set("Deno", deno)?;
    Ok(())
}
