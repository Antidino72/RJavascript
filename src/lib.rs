use anyhow::Context;
use game_command::GameCommandQueue;
use rquickjs::loader::{FileResolver, ScriptLoader};
use rquickjs::{CaughtError, Context as JsContext, Ctx, Error as JsError, Module, Runtime};
use std::path::Path;
pub mod events;
pub mod game_command;
pub mod ops;
mod path;

mod class;
mod test;

pub use test::quickjs;

use events::GameEvent;
pub struct JavascriptRuntime {
    _runtime: Runtime,
    context: JsContext,
}

impl JavascriptRuntime {
    pub fn new(queue: GameCommandQueue, script_path: &Path, sdk: &str) -> anyhow::Result<Self> {
        path::check_valid_file_path(sdk).context("Invalid SDK path")?;
        path::check_valid_file_path(
            script_path
                .to_str()
                .ok_or_else(|| anyhow::anyhow!("Invalid JavaScript module path"))?,
        )
        .context("Invalid JavaScript module path")?;

        let sdk_source = std::fs::read_to_string(sdk)
            .with_context(|| format!("Failed to read JavaScript SDK at {sdk}"))?;
        let script_source = std::fs::read_to_string(script_path)
            .with_context(|| format!("Failed to read game module at {}", script_path.display()))?;
        let module_name = relative_module_path(script_path)?;
        let runtime = Runtime::new().context("Failed to create JavaScript runtime")?;
        runtime.set_loader(FileResolver::default(), ScriptLoader::default());
        let context = JsContext::full(&runtime).context("Failed to create JavaScript context")?;

        context.with(|ctx| -> anyhow::Result<()> {
            ops::install(ctx.clone(), queue)?;
            ctx.eval::<(), _>(sdk_source)
                .map_err(|error| js_error(&ctx, error))
                .context("Failed to initialize the RSource JavaScript SDK")?;
            Module::evaluate(ctx.clone(), module_name, script_source)
                .map_err(|error| js_error(&ctx, error))
                .with_context(|| {
                    format!("Failed to load game module at {}", script_path.display())
                })?
                .finish::<()>()
                .map_err(|error| js_error(&ctx, error))
                .with_context(|| {
                    format!(
                        "Failed to evaluate game module at {}",
                        script_path.display()
                    )
                })?;
            Ok(())
        })?;

        let mut javascript = Self {
            _runtime: runtime,
            context,
        };

        javascript.dispatch(GameEvent::Start)?;
        Ok(javascript)
    }

    pub fn update(&mut self, delta_seconds: f32) -> anyhow::Result<()> {
        self.dispatch(GameEvent::Update(delta_seconds))
    }

    fn dispatch(&mut self, event: GameEvent) -> anyhow::Result<()> {
        events::dispatch(&self.context, event)
    }
}

fn js_error(ctx: &Ctx<'_>, error: JsError) -> anyhow::Error {
    anyhow::anyhow!("{}", CaughtError::from_error(ctx, error))
}

fn relative_module_path(path: &Path) -> anyhow::Result<String> {
    let current_dir = std::env::current_dir()?.canonicalize()?;
    let module_path = path.canonicalize()?;
    let current_components = current_dir.components().collect::<Vec<_>>();
    let module_components = module_path.components().collect::<Vec<_>>();
    let common_components = current_components
        .iter()
        .zip(&module_components)
        .take_while(|(left, right)| left == right)
        .count();

    let mut relative_path = std::path::PathBuf::new();
    for component in current_components.iter().skip(common_components) {
        if matches!(component, std::path::Component::Normal(_)) {
            relative_path.push("..");
        }
    }
    for component in module_components.iter().skip(common_components) {
        relative_path.push(component.as_os_str());
    }

    Ok(relative_path.to_string_lossy().replace('\\', "/"))
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        path::PathBuf,
        sync::atomic::{AtomicUsize, Ordering},
    };

    use super::{
        game_command::{GameCommand, GameCommandQueue},
        JavascriptRuntime,
    };

    static NEXT_SCRIPT_ID: AtomicUsize = AtomicUsize::new(0);

    struct TestScript {
        script_path: PathBuf,
        sdk_path: PathBuf,
    }

    impl TestScript {
        fn new(source: &str) -> Self {
            let id = NEXT_SCRIPT_ID.fetch_add(1, Ordering::Relaxed);
            let directory = std::env::temp_dir()
                .join(format!("rsource-js-runtime-{}-{id}", std::process::id()));
            fs::create_dir_all(&directory).expect("create test script directory");
            let script_path = directory.join("game.js");
            let sdk_path = directory.join("sdk.js");
            fs::write(&script_path, source).expect("write test script");
            fs::write(
                &sdk_path,
                r#"
                    globalThis.RSource = {
                        logger: { info: (message) => Deno.core.ops.op_log(message) },
                        player: {
                            setSpeed: (speed) => Deno.core.ops.op_player_set_walk_speed(0, speed),
                            setRunSpeed: (speed) => Deno.core.ops.op_player_set_run_speed(0, speed),
                        },
                        map: {
                            load: (path) => Deno.core.ops.op_map_load(0, path),
                            current: () => Deno.core.ops.op_map_current(0),
                            unload: () => Deno.core.ops.op_map_unload(0),
                        },
                        ui: { loadHud: (id) => Deno.core.ops.op_ui_load(0, id) },
                    };
                    globalThis.__rsourceCommandPoll = () =>
                        Deno.core.ops.op_command_poll();
                "#,
            )
            .expect("write test SDK");
            Self {
                script_path,
                sdk_path,
            }
        }
    }

    impl Drop for TestScript {
        fn drop(&mut self) {
            if let Some(directory) = self.script_path.parent() {
                let _ = fs::remove_dir_all(directory);
            }
        }
    }

    #[test]
    fn sdk_is_initialized_and_runtime_state_persists_across_updates() {
        let script = TestScript::new(
            r#"
                globalThis.updateCount = 0;
                globalThis.onStart = () => {
                    RSource.logger.info("runtime started");
                    void RSource.player.setSpeed(5);
                    void RSource.map.load("test.rsmap");
                    void RSource.map.current();
                    void RSource.map.unload();
                    void RSource.ui.loadHud("test");
                };
                globalThis.onUpdate = () => {
                    globalThis.updateCount += 1;
                    if (globalThis.updateCount === 2) {
                        void RSource.player.setRunSpeed(8);
                    }
                };
            "#,
        );
        let queue = GameCommandQueue::default();
        let mut runtime = JavascriptRuntime::new(
            queue.clone(),
            &script.script_path,
            script
                .sdk_path
                .to_str()
                .expect("test SDK path should be valid UTF-8"),
        )
        .expect("initialize runtime and load SDK");

        assert_eq!(queue.len(), 5);
        runtime.update(1.0 / 60.0).expect("first update");
        assert_eq!(queue.len(), 5);
        runtime.update(1.0 / 60.0).expect("second update");
        assert_eq!(queue.len(), 6);

        let mut saw_walk_speed = false;
        let mut saw_run_speed = false;
        let mut saw_map_commands = 0;
        let mut saw_hud_load = false;
        queue.execute_pending(|command| match command {
            GameCommand::SetPlayerWalkSpeed { speed, .. } => {
                assert_eq!(speed, 5.0);
                saw_walk_speed = true;
            }
            GameCommand::SetPlayerRunSpeed { speed, .. } => {
                assert_eq!(speed, 8.0);
                saw_run_speed = true;
            }
            GameCommand::LoadMap { path, .. } => {
                assert_eq!(path, "test.rsmap");
                saw_map_commands += 1;
            }
            GameCommand::GetCurrentMap { .. } | GameCommand::UnloadMap { .. } => {
                saw_map_commands += 1;
            }
            GameCommand::LoadHud { hud_id, .. } => {
                assert_eq!(hud_id, "test");
                saw_hud_load = true;
            }
            _ => panic!("unexpected command from SDK integration test"),
        });
        assert!(saw_walk_speed);
        assert!(saw_run_speed);
        assert_eq!(saw_map_commands, 3);
        assert!(saw_hud_load);
    }

    #[test]
    fn game_event_exceptions_are_returned_to_the_engine() {
        let script = TestScript::new(
            r#"
                globalThis.onUpdate = () => {
                    throw new Error("expected update failure");
                };
            "#,
        );
        let mut runtime = JavascriptRuntime::new(
            GameCommandQueue::default(),
            &script.script_path,
            script
                .sdk_path
                .to_str()
                .expect("test SDK path should be valid UTF-8"),
        )
        .expect("initialize runtime");

        let error = runtime.update(1.0 / 60.0).expect_err("update should fail");
        assert!(
            format!("{error:#}").contains("expected update failure"),
            "{error:#}"
        );
    }

    #[test]
    fn game_modules_can_import_relative_modules() {
        let script = TestScript::new(r#"import "./helper.js";"#);
        fs::write(
            script.script_path.with_file_name("helper.js"),
            r#"
                globalThis.onStart = () => {
                    void RSource.player.setSpeed(7);
                };
            "#,
        )
        .expect("write imported JavaScript module");
        let queue = GameCommandQueue::default();

        JavascriptRuntime::new(
            queue.clone(),
            &script.script_path,
            script
                .sdk_path
                .to_str()
                .expect("test SDK path should be valid UTF-8"),
        )
        .expect("initialize runtime with an imported module");

        assert_eq!(queue.len(), 1);
        queue.execute_pending(|command| match command {
            GameCommand::SetPlayerWalkSpeed { speed, .. } => assert_eq!(speed, 7.0),
            _ => panic!("unexpected command from imported module"),
        });
    }
}
