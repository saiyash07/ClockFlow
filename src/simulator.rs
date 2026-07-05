use std::collections::VecDeque;
use rand::Rng;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scenario {
    OpenBrowser,
    SaveLargeFile,
    MathLoop,
    LoadGame,
}

impl Scenario {
    pub fn name(&self) -> &'static str {
        match self {
            Scenario::OpenBrowser => "Open a Web Browser",
            Scenario::SaveLargeFile => "Save Large File to Disk",
            Scenario::MathLoop => "Run Matrix Math Loop",
            Scenario::LoadGame => "Load 3D Game Level",
        }
    }
