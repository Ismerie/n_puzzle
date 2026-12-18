pub enum InputSource {
    GridSize(u16),
    FilePath(String),
}

pub enum Mode {
    AStar,
    UniformCost,
    GreedySearches
}

impl Mode {
    pub const ASTAR: &'static str = "astar";
    pub const UNIFORMCOST: &'static str = "uniformcost";
    pub const GREEDYSEARCHES: &'static str = "greedysearches";
}

pub enum Heuristic {
    Manhattan,
    Euclidean,
    Tiles
}

impl Heuristic {
    pub const MANHATTAN: &'static str = "manhattan";
    pub const EUCLIDEAN: &'static str = "euclidean";
    pub const TILES: &'static str = "tiles";
}

pub struct Config {
    pub source: InputSource,
    pub mode: Mode,
    pub heuristic: Option<Heuristic>,
    pub step: bool,
}
