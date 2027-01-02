//! The commands of the keymap that work in the window.

use floem::{
    reactive::{SignalGet, SignalUpdate},
    ui_events::keyboard::Modifiers,
    window::Window,
};
use lapce_core::{command::FocusCommand, mode::Mode};

use crate::{
    app::{AppCommand, AppData},
    command::{CommandExecuted, CommandKind, LapceCommand, LapceWorkbenchCommand},
    config::LapceConfig,
    keypress::{KeyPressFocus, condition::Condition},
};

pub struct AgentsKeys {
    app: AppData,
    window: Window,
}

impl AgentsKeys {
    pub fn new(app: AppData, window: Window) -> Self {
        Self { app, window }
    }

    fn zoom(&self, scale: f64) {
        let scale = scale.clamp(0.1, 4.0);
        self.app.window_scale.set(scale);
        LapceConfig::update_file("ui", "scale", toml_edit::Value::from(scale));
    }
}

impl std::fmt::Debug for AgentsKeys {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("AgentsKeys")
    }
}

impl KeyPressFocus for AgentsKeys {
    fn get_mode(&self) -> Mode {
        match self.app.config.get_untracked().core.modal {
            true => Mode::Normal,
            false => Mode::Insert,
        }
    }

    fn check_condition(&self, _: Condition) -> bool {
        false
    }

    fn run_command(
        &self,
        command: &LapceCommand,
        _: Option<usize>,
        _: Modifiers,
    ) -> CommandExecuted {
        use LapceWorkbenchCommand::*;
        let scale = self.app.window_scale.get_untracked();
        let send = |command| self.app.app_command.send(command);
        match &command.kind {
            CommandKind::Workbench(Quit) => send(AppCommand::Quit),
            CommandKind::Workbench(NewWindow) => {
                send(AppCommand::NewWindow { folder: None })
            }
            CommandKind::Workbench(OpenAgentsWindow) => {
                send(AppCommand::OpenAgentsWindow)
            }
            CommandKind::Workbench(CloseWindow) => self.window.close(),
            // Cmd+W there, and the window has nothing smaller to close.
            CommandKind::Focus(FocusCommand::SplitClose)
                if cfg!(target_os = "macos") =>
            {
                self.window.close()
            }
            CommandKind::Workbench(ZoomIn) => self.zoom(scale + 0.1),
            CommandKind::Workbench(ZoomOut) => self.zoom(scale - 0.1),
            CommandKind::Workbench(ZoomReset) => self.zoom(1.0),
            _ => return CommandExecuted::No,
        }
        CommandExecuted::Yes
    }

    fn receive_char(&self, _: &str) {}

    fn takes_text(&self) -> bool {
        false
    }
}
