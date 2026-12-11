pub enum InputSource {
    GridSize(usize),
    FilePath(String),
}

pub enum Mode {
    AStar,
    UniformCost,
    GreedySearches
}

pub enum Heuristic {
    Manhattan,
}

pub struct Config {
    pub source: InputSource,
    pub mode: Mode,
    pub heuristic: Heuristic,
}
