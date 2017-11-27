use config::Settings;

pub struct State {
    settings: Settings
}

impl State {
    pub fn new(settings: Settings) -> State {
        State { settings }
    }
}