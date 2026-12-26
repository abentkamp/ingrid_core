//! Random generation of block patterns for dense, newspaper-style grids.
//!
//! A pattern is only the arrangement of blocks; filling it is the job of the backtracking search.
//! The generator uses simulated annealing over block moves. It minimizes a weighted sum of hard
//! constraint violations (which must reach zero) and soft penalties (which describe what tends
//! to make dense grids fillable), and keeps going until the soft penalty is low, rather than
//! stopping at the first legal grid. Grids that only just satisfy every limit turned out to be
//! much harder to fill than ones that resemble hand-made grids.

use rand::prelude::*;

/// Weight of one hard violation relative to one unit of soft penalty.
const HARD_WEIGHT: f64 = 100.0;

/// Constraints and targets for generated patterns.
#[derive(Debug, Clone)]
pub struct PatternConfig {
    pub width: usize,
    pub height: usize,

    /// Inclusive range for the number of blocks.
    pub min_blocks: usize,
    pub max_blocks: usize,

    /// Hard limit on entry length.
    pub max_len: usize,

    /// Hard rule: no two blocks may share an edge.
    pub forbid_adjacent_blocks: bool,

    /// Hard rule: both letters of every 2-letter entry must also belong to a crossing entry.
    pub require_crossed_two_letter_entries: bool,

    /// Hard rule: no entry shorter than this (2 allows everything, 3 forbids 2-letter entries,
    /// 4 also forbids 3-letter entries).
    pub min_entry_len: usize,

    /// Soft penalty per 2-letter and per 3-letter entry, to keep short entries as rare as
    /// possible. When either is above zero, the search doesn't stop at the first acceptable
    /// pattern: it runs `best_of` full restarts and keeps the pattern with the lowest penalty.
    pub two_letter_weight: f64,
    pub three_letter_weight: f64,
    pub best_of: usize,

    /// Generate patterns with 180° rotational symmetry (block at a cell ⇔ block at the opposite
    /// cell), as in classic crosswords.
    pub symmetric: bool,

    /// Entries longer than this are "long": allowed, but penalized.
    pub long_threshold: usize,

    /// Soft limit on the number of long entries.
    pub max_long_entries: usize,

    /// Soft limit on the number of 2-letter entries.
    pub max_two_letter_entries: usize,

    /// Soft range for the total number of entries.
    pub min_entries: usize,
    pub max_entries: usize,

    /// Soft minimum for the number of white cells that belong to only one entry.
    pub min_single_entry_cells: usize,

    /// The search stops once hard violations are zero and the soft penalty is at most this.
    pub target_soft_penalty: f64,

    /// Annealing steps per restart.
    pub steps_per_restart: usize,

    /// Restarts before giving up.
    pub max_restarts: usize,
}

impl PatternConfig {
    /// Settings modelled on the hand-made 17x8 grid: 22 blocks, no adjacent blocks, longest entry
    /// 8, 46 entries, 4 of them 2-letter, 17 cells in only one entry.
    #[must_use]
    pub fn like_original_17x8() -> PatternConfig {
        PatternConfig {
            width: 17,
            height: 8,
            min_blocks: 20,
            max_blocks: 24,
            max_len: 10,
            forbid_adjacent_blocks: true,
            require_crossed_two_letter_entries: true,
            min_entry_len: 2,
            two_letter_weight: 0.0,
            three_letter_weight: 0.0,
            best_of: 5,
            symmetric: false,
            long_threshold: 8,
            max_long_entries: 2,
            max_two_letter_entries: 4,
            min_entries: 40,
            max_entries: 52,
            min_single_entry_cells: 12,
            target_soft_penalty: 2.0,
            steps_per_restart: 5000,
            max_restarts: 200,
        }
    }
}

/// Direction of an entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Dir {
    Across,
    Down,
}

/// An entry (run of 2 or more white cells) in a pattern, with zero-indexed coordinates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatternEntry {
    pub row: usize,
    pub col: usize,
    pub dir: Dir,
    pub len: usize,
}

/// A block pattern, stored row-major with `true` for blocks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pattern {
    pub width: usize,
    pub height: usize,
    pub blocks: Vec<bool>,
}

/// Measurements of a pattern, used both for scoring and for reporting.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PatternStats {
    pub blocks: usize,
    pub entries: usize,
    pub two_letter_entries: usize,
    pub three_letter_entries: usize,
    pub long_entries: usize,
    pub longest_entry: usize,

    /// Sum over all runs of how far they exceed `max_len`.
    pub excess_length: usize,

    /// White cells that belong to no entry.
    pub orphan_cells: usize,

    /// White cells that belong to exactly one entry.
    pub single_entry_cells: usize,

    /// Cells of 2-letter entries that no crossing entry runs through.
    pub uncrossed_two_letter_cells: usize,

    /// Number of connected components of white cells.
    pub components: usize,

    /// Pairs of blocks sharing an edge.
    pub adjacent_block_pairs: usize,
}

impl Pattern {
    /// Parse a template with `#` for blocks and anything else for white cells.
    pub fn from_template(template: &str) -> Result<Pattern, String> {
        let rows: Vec<&str> = template
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .collect();
        let height = rows.len();
        if height == 0 {
            return Err("Pattern must have at least one row".into());
        }
        let width = rows[0].chars().count();
        if rows.iter().any(|row| row.chars().count() != width) {
            return Err("Rows in pattern must all be the same length".into());
        }
        let blocks = rows
            .iter()
            .flat_map(|row| row.chars().map(|ch| ch == '#'))
            .collect();
        Ok(Pattern {
            width,
            height,
            blocks,
        })
    }

    /// Render as a template with `#` for blocks and `.` for white cells, one row per line.
    #[must_use]
    pub fn to_template(&self) -> String {
        self.blocks
            .chunks(self.width)
            .map(|row| {
                row.iter()
                    .map(|&block| if block { '#' } else { '.' })
                    .collect::<String>()
                    + "\n"
            })
            .collect()
    }

    #[must_use]
    pub fn is_block(&self, row: usize, col: usize) -> bool {
        self.blocks[row * self.width + col]
    }

    /// All runs of white cells as `(row, col, dir, len)`, including 1-letter runs.
    fn runs(&self) -> Vec<PatternEntry> {
        let mut runs = vec![];
        for row in 0..self.height {
            let mut col = 0;
            while col < self.width {
                if self.is_block(row, col) {
                    col += 1;
                    continue;
                }
                let start = col;
                while col < self.width && !self.is_block(row, col) {
                    col += 1;
                }
                runs.push(PatternEntry {
                    row,
                    col: start,
                    dir: Dir::Across,
                    len: col - start,
                });
            }
        }
        for col in 0..self.width {
            let mut row = 0;
            while row < self.height {
                if self.is_block(row, col) {
                    row += 1;
                    continue;
                }
                let start = row;
                while row < self.height && !self.is_block(row, col) {
                    row += 1;
                }
                runs.push(PatternEntry {
                    row: start,
                    col,
                    dir: Dir::Down,
                    len: row - start,
                });
            }
        }
        runs
    }

    /// The entries of the pattern: runs of 2 or more white cells, matching how Ingrid's template
    /// parser defines slots. Across entries come first, each direction in reading order.
    #[must_use]
    pub fn entries(&self) -> Vec<PatternEntry> {
        let mut entries: Vec<_> = self.runs().into_iter().filter(|run| run.len >= 2).collect();
        entries.sort_by_key(|entry| (entry.dir, entry.row, entry.col));
        entries
    }

    #[must_use]
    pub fn stats(&self, max_len: usize, long_threshold: usize) -> PatternStats {
        let mut stats = PatternStats {
            blocks: self.blocks.iter().filter(|&&block| block).count(),
            ..PatternStats::default()
        };

        let mut entry_count_by_cell = vec![0u8; self.blocks.len()];
        let mut two_letter_cells = vec![];
        for run in self.runs() {
            stats.excess_length += run.len.saturating_sub(max_len);
            if run.len < 2 {
                continue;
            }
            stats.entries += 1;
            stats.longest_entry = stats.longest_entry.max(run.len);
            if run.len == 2 {
                stats.two_letter_entries += 1;
            }
            if run.len == 3 {
                stats.three_letter_entries += 1;
            }
            if run.len > long_threshold {
                stats.long_entries += 1;
            }
            for i in 0..run.len {
                let (row, col) = match run.dir {
                    Dir::Across => (run.row, run.col + i),
                    Dir::Down => (run.row + i, run.col),
                };
                entry_count_by_cell[row * self.width + col] += 1;
                if run.len == 2 {
                    two_letter_cells.push(row * self.width + col);
                }
            }
        }
        stats.uncrossed_two_letter_cells = two_letter_cells
            .iter()
            .filter(|&&idx| entry_count_by_cell[idx] < 2)
            .count();
        for (idx, &block) in self.blocks.iter().enumerate() {
            if block {
                continue;
            }
            match entry_count_by_cell[idx] {
                0 => stats.orphan_cells += 1,
                1 => stats.single_entry_cells += 1,
                _ => {}
            }
        }

        // Connected components of white cells (4-neighbourhood).
        let mut seen = vec![false; self.blocks.len()];
        let mut stack = vec![];
        for start in 0..self.blocks.len() {
            if self.blocks[start] || seen[start] {
                continue;
            }
            stats.components += 1;
            seen[start] = true;
            stack.push(start);
            while let Some(idx) = stack.pop() {
                let (row, col) = (idx / self.width, idx % self.width);
                let mut neighbours = [None; 4];
                if row > 0 {
                    neighbours[0] = Some(idx - self.width);
                }
                if row + 1 < self.height {
                    neighbours[1] = Some(idx + self.width);
                }
                if col > 0 {
                    neighbours[2] = Some(idx - 1);
                }
                if col + 1 < self.width {
                    neighbours[3] = Some(idx + 1);
                }
                for next in neighbours.into_iter().flatten() {
                    if !self.blocks[next] && !seen[next] {
                        seen[next] = true;
                        stack.push(next);
                    }
                }
            }
        }

        for row in 0..self.height {
            for col in 0..self.width {
                if !self.is_block(row, col) {
                    continue;
                }
                if col + 1 < self.width && self.is_block(row, col + 1) {
                    stats.adjacent_block_pairs += 1;
                }
                if row + 1 < self.height && self.is_block(row + 1, col) {
                    stats.adjacent_block_pairs += 1;
                }
            }
        }

        stats
    }
}

/// Number of hard-constraint violations; zero means the pattern is legal.
#[must_use]
pub fn hard_violations(stats: &PatternStats, config: &PatternConfig) -> usize {
    let block_range_violation = if stats.blocks < config.min_blocks {
        config.min_blocks - stats.blocks
    } else {
        stats.blocks.saturating_sub(config.max_blocks)
    };
    stats.orphan_cells
        + stats.excess_length
        + stats.components.saturating_sub(1)
        + if config.forbid_adjacent_blocks {
            stats.adjacent_block_pairs
        } else {
            0
        }
        + if config.require_crossed_two_letter_entries {
            stats.uncrossed_two_letter_cells
        } else {
            0
        }
        + if config.min_entry_len > 2 {
            stats.two_letter_entries
        } else {
            0
        }
        + if config.min_entry_len > 3 {
            stats.three_letter_entries
        } else {
            0
        }
        + block_range_violation
}

/// The part of the soft penalty that counts short entries (zero unless weights are set).
#[must_use]
pub fn short_entry_penalty(stats: &PatternStats, config: &PatternConfig) -> f64 {
    config.two_letter_weight * stats.two_letter_entries as f64
        + config.three_letter_weight * stats.three_letter_entries as f64
}

/// Soft penalty: how far the pattern is from the targets that make dense grids fillable.
#[must_use]
pub fn soft_penalty(stats: &PatternStats, config: &PatternConfig) -> f64 {
    let mut penalty = 0.0;

    // Each long entry costs a little, and going over the limit costs a lot.
    penalty += stats.long_entries as f64;
    penalty += 10.0 * stats.long_entries.saturating_sub(config.max_long_entries) as f64;

    penalty += 3.0
        * stats
            .two_letter_entries
            .saturating_sub(config.max_two_letter_entries) as f64;

    if stats.entries < config.min_entries {
        penalty += 2.0 * (config.min_entries - stats.entries) as f64;
    } else if stats.entries > config.max_entries {
        penalty += 2.0 * (stats.entries - config.max_entries) as f64;
    }

    penalty += 0.5
        * config
            .min_single_entry_cells
            .saturating_sub(stats.single_entry_cells) as f64;

    penalty
}

/// Does the pattern satisfy every hard constraint?
#[must_use]
pub fn is_legal(pattern: &Pattern, config: &PatternConfig) -> bool {
    hard_violations(&pattern.stats(config.max_len, config.long_threshold), config) == 0
}

/// (hard violations, soft penalty without short entries, short-entry penalty).
fn energy(pattern: &Pattern, config: &PatternConfig) -> (usize, f64, f64) {
    let stats = pattern.stats(config.max_len, config.long_threshold);
    (
        hard_violations(&stats, config),
        soft_penalty(&stats, config),
        short_entry_penalty(&stats, config),
    )
}

/// Generate a pattern that satisfies the hard constraints and has a soft penalty of at most
/// `config.target_soft_penalty`, or `None` if that wasn't reached within `max_restarts`.
///
/// With short-entry weights set, the target applies to the soft penalty without them, and the
/// search keeps going: it runs up to `best_of` restarts that reach the target and returns the
/// pattern with the fewest (weighted) short entries seen in any of them.
pub fn generate_pattern<R: Rng>(config: &PatternConfig, rng: &mut R) -> Option<Pattern> {
    let cell_count = config.width * config.height;
    assert!(config.min_blocks <= config.max_blocks && config.max_blocks < cell_count);
    let minimize_short = config.two_letter_weight > 0.0 || config.three_letter_weight > 0.0;

    let mut best: Option<(f64, Pattern)> = None;
    let mut successful_restarts = 0;

    for _ in 0..config.max_restarts {
        let mut block_count = rng.random_range(config.min_blocks..=config.max_blocks);
        let mut cells: Vec<usize> = (0..cell_count).collect();
        cells.shuffle(rng);
        let mut blocks = vec![false; cell_count];
        if config.symmetric {
            // Without a centre cell, symmetric patterns have an even number of blocks.
            let has_centre = cell_count % 2 == 1;
            if !has_centre && block_count % 2 == 1 {
                block_count = if block_count > config.min_blocks { block_count - 1 } else { block_count + 1 };
            }
            let mut placed = 0;
            for &idx in &cells {
                let mirror = cell_count - 1 - idx;
                if placed >= block_count || blocks[idx] {
                    continue;
                }
                if mirror == idx {
                    if (block_count - placed) % 2 == 1 {
                        blocks[idx] = true;
                        placed += 1;
                    }
                } else if block_count - placed >= 2 {
                    blocks[idx] = true;
                    blocks[mirror] = true;
                    placed += 2;
                }
            }
        } else {
            for &idx in &cells[..block_count] {
                blocks[idx] = true;
            }
        }
        let mut pattern = Pattern {
            width: config.width,
            height: config.height,
            blocks,
        };

        let mut reached_target = false;
        let (mut hard, mut soft, mut short) = energy(&pattern, config);
        for step in 0..config.steps_per_restart {
            if hard == 0 && soft <= config.target_soft_penalty {
                if !minimize_short {
                    return Some(pattern);
                }
                reached_target = true;
                if best.as_ref().map_or(true, |(score, _)| short < *score) {
                    best = Some((short, pattern.clone()));
                }
            }

            // Temperature falls linearly from 3.0 to 0.05 over the restart.
            let progress = step as f64 / config.steps_per_restart as f64;
            let temperature = 3.0 * (1.0 - progress) + 0.05 * progress;

            // Move a random block to a random white cell.
            let block_cells: Vec<usize> = (0..cell_count).filter(|&i| pattern.blocks[i]).collect();
            let white_cells: Vec<usize> =
                (0..cell_count).filter(|&i| !pattern.blocks[i]).collect();
            let from = *block_cells.choose(rng).unwrap();
            let to = *white_cells.choose(rng).unwrap();
            // In symmetric mode the mirror cells move along (cell i mirrors cell n-1-i).
            let (from_m, to_m) = (cell_count - 1 - from, cell_count - 1 - to);
            if config.symmetric && (pattern.blocks[to_m] || (from == from_m) != (to == to_m)) {
                continue;
            }
            pattern.blocks[from] = false;
            pattern.blocks[to] = true;
            if config.symmetric {
                pattern.blocks[from_m] = false;
                pattern.blocks[to_m] = true;
            }

            let (new_hard, new_soft, new_short) = energy(&pattern, config);
            let delta = HARD_WEIGHT * (new_hard as f64 - hard as f64)
                + (new_soft + new_short - soft - short);
            if delta <= 0.0 || rng.random::<f64>() < (-delta / temperature).exp() {
                hard = new_hard;
                soft = new_soft;
                short = new_short;
            } else {
                pattern.blocks[to] = false;
                pattern.blocks[from] = true;
                if config.symmetric {
                    pattern.blocks[to_m] = false;
                    pattern.blocks[from_m] = true;
                }
            }
        }

        if hard == 0 && soft <= config.target_soft_penalty {
            if !minimize_short {
                return Some(pattern);
            }
            reached_target = true;
            if best.as_ref().map_or(true, |(score, _)| short < *score) {
                best = Some((short, pattern.clone()));
            }
        }
        if reached_target {
            successful_restarts += 1;
            if successful_restarts >= config.best_of {
                break;
            }
        }
    }

    best.map(|(_, pattern)| pattern)
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const ORIGINAL: &str = indoc! {"
        ......#.....#....
        ....#....#.......
        ......#.....#.#..
        ..#......#.#....#
        #.....#.#....#...
        ...#.#.....#.....
        ........#....#...
        .....#.....#.....
    "};

    #[test]
    fn original_grid_stats() {
        let pattern = Pattern::from_template(ORIGINAL).unwrap();
        let stats = pattern.stats(10, 8);
        assert_eq!(stats.blocks, 22);
        assert_eq!(stats.entries, 46);
        assert_eq!(stats.two_letter_entries, 4);
        assert_eq!(stats.longest_entry, 8);
        assert_eq!(stats.long_entries, 0);
        assert_eq!(stats.single_entry_cells, 17);
        assert_eq!(stats.orphan_cells, 0);
        assert_eq!(stats.components, 1);
        assert_eq!(stats.adjacent_block_pairs, 0);
        assert_eq!(stats.uncrossed_two_letter_cells, 0);
    }

    #[test]
    fn original_grid_passes_all_constraints() {
        let config = PatternConfig::like_original_17x8();
        let pattern = Pattern::from_template(ORIGINAL).unwrap();
        let stats = pattern.stats(config.max_len, config.long_threshold);
        assert_eq!(hard_violations(&stats, &config), 0);
        assert!(soft_penalty(&stats, &config) <= config.target_soft_penalty);
    }

    #[test]
    fn template_round_trip() {
        let pattern = Pattern::from_template(ORIGINAL).unwrap();
        assert_eq!(pattern.to_template(), ORIGINAL);
    }

    #[test]
    fn detects_orphan_cells() {
        // The middle cell of the top row is boxed in horizontally and vertically.
        let pattern = Pattern::from_template("..#.#..\n...#...\n").unwrap();
        let stats = pattern.stats(10, 8);
        assert_eq!(stats.orphan_cells, 1);
    }

    #[test]
    fn detects_long_runs() {
        let pattern = Pattern::from_template("............\n").unwrap();
        let stats = pattern.stats(10, 8);
        assert_eq!(stats.longest_entry, 12);
        assert_eq!(stats.excess_length, 2);
    }

    #[test]
    fn detects_disconnected_regions() {
        let pattern = Pattern::from_template("..#..\n..#..\n").unwrap();
        assert_eq!(pattern.stats(10, 8).components, 2);
    }

    #[test]
    fn detects_uncrossed_two_letter_entries() {
        // Across "..": the left cell is crossed by a down entry, the right one is not.
        let pattern = Pattern::from_template("..#\n.##\n").unwrap();
        let stats = pattern.stats(10, 8);
        assert_eq!(stats.two_letter_entries, 2);
        assert_eq!(stats.uncrossed_two_letter_cells, 2);
        let pattern = Pattern::from_template("..\n..\n").unwrap();
        assert_eq!(pattern.stats(10, 8).uncrossed_two_letter_cells, 0);
    }

    #[test]
    fn min_entry_len_is_a_hard_rule() {
        let mut config = PatternConfig::like_original_17x8();
        config.min_entry_len = 4;
        config.min_entries = 20;
        for seed in 0..3 {
            let mut rng = SmallRng::seed_from_u64(seed);
            if let Some(pattern) = generate_pattern(&config, &mut rng) {
                let stats = pattern.stats(config.max_len, config.long_threshold);
                assert_eq!(stats.two_letter_entries + stats.three_letter_entries, 0);
                assert!(is_legal(&pattern, &config));
            }
        }
    }

    #[test]
    fn short_entry_weights_reduce_short_entries() {
        let base = PatternConfig::like_original_17x8();
        let mut weighted = base.clone();
        weighted.two_letter_weight = 5.0;
        weighted.three_letter_weight = 2.0;
        weighted.min_entries = 30;
        let count = |config: &PatternConfig| -> usize {
            (0..5)
                .map(|seed| {
                    let mut rng = SmallRng::seed_from_u64(seed);
                    let p = generate_pattern(config, &mut rng).expect("pattern");
                    let s = p.stats(config.max_len, config.long_threshold);
                    s.two_letter_entries + s.three_letter_entries
                })
                .sum()
        };
        assert!(count(&weighted) < count(&base));
    }

    #[test]
    fn symmetric_patterns_are_symmetric_and_legal() {
        for (w, h) in [(17, 8), (16, 16)] {
            let mut config = PatternConfig::like_original_17x8();
            config.width = w;
            config.height = h;
            config.symmetric = true;
            config.min_entry_len = 4;
            config.min_entries = 20;
            config.max_entries = 100;
            if h == 16 {
                config.min_blocks = 46;
                config.max_blocks = 52;
                config.steps_per_restart = 10_000;
            }
            let mut rng = SmallRng::seed_from_u64(7);
            let p = generate_pattern(&config, &mut rng).expect("pattern");
            let n = p.blocks.len();
            assert!((0..n).all(|i| p.blocks[i] == p.blocks[n - 1 - i]), "{w}x{h} not symmetric");
            assert!(is_legal(&p, &config));
        }
    }

    #[test]
    fn detects_adjacent_blocks() {
        let pattern = Pattern::from_template("..##..\n...#..\n").unwrap();
        assert_eq!(pattern.stats(10, 8).adjacent_block_pairs, 2);
    }

    #[test]
    fn entries_skip_one_letter_runs() {
        let pattern = Pattern::from_template(".#..\n").unwrap();
        assert_eq!(
            pattern.entries(),
            vec![PatternEntry {
                row: 0,
                col: 2,
                dir: Dir::Across,
                len: 2
            }]
        );
    }

    #[test]
    fn generated_patterns_are_legal_and_deterministic() {
        let config = PatternConfig::like_original_17x8();
        for seed in 0..20 {
            let mut rng = SmallRng::seed_from_u64(seed);
            let pattern = generate_pattern(&config, &mut rng).expect("pattern");
            assert!(is_legal(&pattern, &config), "seed {seed}");
            let mut rng = SmallRng::seed_from_u64(seed);
            assert_eq!(generate_pattern(&config, &mut rng), Some(pattern));
        }
    }
}
