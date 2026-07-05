use std::collections::VecDeque;
use rand::Rng;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scenario {
    OpenBrowser,
    SaveLargeFile,
    MathLoop,
    LoadGame,
}
