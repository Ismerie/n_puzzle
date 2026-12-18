use std::io::{self, IsTerminal, Write};
use std::process::Command;

use crate::puzzle::Puzzle;
use crate::solver::{score, NeighborStatus, Step};
use crate::utils::config::{Heuristic, Mode};

// Codes ANSI : couleurs et contrôle du terminal.
const RESET: &str = "\x1B[0m";
const YELLOW: &str = "\x1B[1;33m"; // pièce qui vient de bouger (séquence)
const GREEN: &str = "\x1B[32m"; // pièce à sa place
const GRAY: &str = "\x1B[90m"; // case vide

const SEPARATOR: &str = "  →  "; // entre deux grilles côte à côte
const BLANK_SEPARATOR: &str = "     ";
const DEFAULT_COLUMNS: usize = 100;

// Couleurs seulement dans un vrai terminal (pas si on redirige vers un fichier).
fn use_color() -> bool {
    io::stdout().is_terminal()
}

// ---------- Mode pas à pas (--step) ----------

// Affiche chaque étape de la recherche et attend Entrée avant de continuer.
pub struct Stepper<'a> {
    goal: &'a [u16],
    mode: &'a Mode,
    title: String,
    color: bool,
}

impl<'a> Stepper<'a> {
    pub fn new(goal: &'a [u16], mode: &'a Mode, heuristic: Option<&Heuristic>) -> Self {
        Stepper { goal, mode, title: title(mode, heuristic), color: use_color() }
    }

    // Renvoie false si l'utilisateur veut finir sans pas à pas (q).
    pub fn show(&mut self, step: &Step) -> bool {
        let f = |g, h| score(self.mode, g, h);
        println!("──────── Étape {} · {} ({}) ────────", step.explored, self.title, formula(self.mode));
        println!(
            "Sorti de la file (le plus petit f) : f = {}   g = {}   h = {}",
            f(step.g, step.h), step.g, step.h
        );
        for line in grid(step.puzzle, self.goal, None, self.color) {
            println!("{}", line);
        }
        if step.is_goal {
            println!("C'est le but : la recherche s'arrête.\n");
            return false;
        }

        // Les voisins côte à côte, avec leur f, g, h et ce qu'on en fait.
        println!("\nSes voisins :");
        let blocks: Vec<Vec<String>> = step
            .neighbors
            .iter()
            .map(|n| {
                let mut lines = vec![format!("f = {}  (g {} + h {})", f(n.g, n.h), n.g, n.h)];
                lines.extend(grid(&n.puzzle, self.goal, Some(step.puzzle.blank), self.color));
                lines.push(status_text(&n.status).to_string());
                lines
            })
            .collect();
        print_side_by_side(&blocks, "     ");

        let scores: Vec<String> = step.next_scores.iter().map(|s| s.to_string()).collect();
        let more = if step.open_len > scores.len() { ", ..." } else { "" };
        println!("File d'attente : {} états, plus petits f : {}{}", step.open_len, scores.join(", "), more);
        println!("En mémoire : {} états", step.in_memory);
        print!("[Entrée] étape suivante   [q + Entrée] finir sans pas à pas : ");
        io::stdout().flush().unwrap();

        let mut answer = String::new();
        // Fin de l'entrée (Ctrl+D ou pas de clavier) : on finit aussi.
        let read = io::stdin().read_line(&mut answer).unwrap_or(0);
        println!();
        read > 0 && answer.trim() != "q"
    }
}

fn formula(mode: &Mode) -> &'static str {
    match mode {
        Mode::AStar => "f = g + h",
        Mode::GreedySearches => "f = h",
        Mode::UniformCost => "f = g",
    }
}

fn status_text(status: &NeighborStatus) -> &'static str {
    match status {
        NeighborStatus::New => "nouveau → file",
        NeighborStatus::Closed => "déjà exploré → ignoré",
        NeighborStatus::NotBetter => "déjà en file → ignoré",
        NeighborStatus::Shorter => "plus court → mis à jour",
    }
}

fn title(mode: &Mode, heuristic: Option<&Heuristic>) -> String {
    let mode = match mode {
        Mode::AStar => "A*",
        Mode::UniformCost => "Uniform-cost",
        Mode::GreedySearches => "Greedy",
    };
    match heuristic {
        Some(Heuristic::Manhattan) => format!("{} · Manhattan", mode),
        Some(Heuristic::Euclidean) => format!("{} · Euclidienne", mode),
        Some(Heuristic::Tiles) => format!("{} · Tuiles mal placées", mode),
        None => mode.to_string(),
    }
}

// ---------- Séquence des états (grilles côte à côte) ----------

// Affiche tous les états, plusieurs par ligne selon la largeur du terminal.
pub fn print_sequence(path: &[Puzzle], goal: &[u16]) {
    let color = use_color();

    // Chaque état = un bloc de lignes : un titre puis la grille.
    let blocks: Vec<Vec<String>> = (0..path.len())
        .map(|i| {
            let mut lines = vec![match moved_tile(path, i) {
                Some((tile, arrow)) => format!("État {} · {} {}", i, tile, arrow),
                None => format!("État {}", i),
            }];
            let moved = if i > 0 { Some(path[i - 1].blank) } else { None };
            lines.extend(grid(&path[i], goal, moved, color));
            lines
        })
        .collect();

    print_side_by_side(&blocks, SEPARATOR);
}

// Affiche des blocs de lignes côte à côte, en passant à la ligne si le terminal est trop étroit.
// `separator` est placé entre deux blocs, au milieu de leur hauteur.
fn print_side_by_side(blocks: &[Vec<String>], separator: &str) {
    if blocks.is_empty() {
        return;
    }
    // Tous les blocs ont la même largeur visible : celle du plus large.
    let width = blocks.iter().flatten().map(|l| visible_len(l)).max().unwrap_or(0);
    let sep_len = visible_len(separator);
    let per_row = ((terminal_columns() + sep_len) / (width + sep_len)).max(1);
    let height = blocks[0].len();
    let middle = height / 2; // la flèche se met au milieu de la grille

    for row in blocks.chunks(per_row) {
        for line in 0..height {
            let mut out = String::new();
            for (k, block) in row.iter().enumerate() {
                if k > 0 {
                    out += if line == middle { separator } else { BLANK_SEPARATOR };
                }
                let text = &block[line];
                out += text;
                out += &" ".repeat(width - visible_len(text)); // complète jusqu'à `width`
            }
            println!("{}", out.trim_end());
        }
        println!();
    }
}

// Largeur du terminal : variable COLUMNS, sinon `tput cols`, sinon 100.
fn terminal_columns() -> usize {
    if let Some(n) = std::env::var("COLUMNS").ok().and_then(|c| c.parse().ok()) {
        return n;
    }
    Command::new("tput")
        .arg("cols")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(DEFAULT_COLUMNS)
}

// Nombre de caractères affichés (sans compter les codes couleur ANSI).
fn visible_len(s: &str) -> usize {
    let mut len = 0;
    let mut in_code = false;
    for c in s.chars() {
        if c == '\x1B' {
            in_code = true;
        } else if in_code {
            if c == 'm' {
                in_code = false;
            }
        } else {
            len += 1;
        }
    }
    len
}

// ---------- Commun ----------

// Pièce déplacée pour arriver à l'état i, et sens de son glissement.
// La pièce arrive là où était le vide juste avant.
fn moved_tile(path: &[Puzzle], i: usize) -> Option<(u16, &'static str)> {
    if i == 0 {
        return None;
    }
    let before = path[i - 1].blank as isize;
    let after = path[i].blank as isize;
    let n = path[i].size as isize;
    let arrow = match before - after {
        d if d == -n => "↑",
        d if d == n => "↓",
        -1 => "←",
        _ => "→",
    };
    Some((path[i].tiles[before as usize], arrow))
}

// Grille encadrée de l'état i, ligne par ligne : ┌───┬───┐ / │ 1 │ 2 │ / ...
// `moved` : indice de la case de la pièce qui vient de bouger (en jaune), s'il y en a une.
fn grid(state: &Puzzle, goal: &[u16], moved: Option<u16>, color: bool) -> Vec<String> {
    let n = state.size;
    let width = (n * n - 1).to_string().len() + 2; // chiffres + 1 espace de chaque côté
    let border = |left: &str, mid: &str, right: &str| {
        format!("{}{}{}", left, vec!["─".repeat(width); n.into()].join(mid), right)
    };

    let mut lines = vec![border("┌", "┬", "┐")];
    for row in 0..n {
        let mut line = String::from("│");
        for col in 0..n {
            let idx = (row * n + col) as usize;
            let value = state.tiles[idx];
            // On aligne le texte AVANT d'ajouter la couleur.
            let text = if value == 0 { "·".to_string() } else { value.to_string() };
            let padded = format!("{:>w$} ", text, w = width - 1);
            let code = if !color {
                ""
            } else if value == 0 {
                GRAY
            } else if Some(idx) == moved.map(usize::from) {
                YELLOW
            } else if value == goal[idx] {
                GREEN
            } else {
                ""
            };
            if code.is_empty() {
                line += &format!("{}│", padded);
            } else {
                line += &format!("{}{}{}│", code, padded, RESET);
            }
        }
        lines.push(line);
        lines.push(if row + 1 < n { border("├", "┼", "┤") } else { border("└", "┴", "┘") });
    }
    lines
}
