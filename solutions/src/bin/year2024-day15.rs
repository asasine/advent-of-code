//! Day 15: Warehouse Woes
//!
//! https://adventofcode.com/2024/day/15

use core::fmt;
use std::str::FromStr;

use solutions::grid::{Coordinate, Direction, Grid};
use tracing::{debug, instrument, trace};

#[instrument(skip(input), level = "debug")]
fn part1(input: &str) -> usize {
    let mut warehouse = Warehouse::from_str(input).unwrap();
    debug!("{}", warehouse.grid);
    warehouse.simulate();
    warehouse.sum_box_gps()
}

#[instrument(skip(input), level = "debug")]
fn part2(input: &str) -> usize {
    let mut warehouse = Warehouse::from_str(input).unwrap().into_part2();
    debug!("{}", warehouse.grid);
    warehouse.simulate();
    warehouse.sum_box_gps()
}

fn main() {
    solutions::main_v1(part1, part2)
}

#[derive(Debug, Clone, Copy)]
enum Cell {
    Empty,
    Box,
    LeftBox,
    RightBox,
    Wall,
    Robot,
}

impl TryFrom<char> for Cell {
    type Error = char;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '.' => Ok(Self::Empty),
            'O' => Ok(Self::Box),
            '#' => Ok(Self::Wall),
            '@' => Ok(Self::Robot),
            _ => Err(value),
        }
    }
}

impl fmt::Display for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let c = match self {
            Self::Empty => '.',
            Self::Box => 'O',
            Self::LeftBox => '[',
            Self::RightBox => ']',
            Self::Wall => '#',
            Self::Robot => '@',
        };
        write!(f, "{}", c)
    }
}

#[derive(Debug, Clone)]
struct WarehouseGrid(Grid<Cell>);

impl FromStr for WarehouseGrid {
    type Err = char;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let grid = Grid::from_str(s)?;
        Ok(Self(grid))
    }
}

impl fmt::Display for WarehouseGrid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl WarehouseGrid {
    fn footprint(&self, anchor: Coordinate) -> impl Iterator<Item = Coordinate> + use<> {
        let right = matches!(self.0.get(anchor), Some(Cell::LeftBox))
            .then(|| anchor.try_move(Direction::Right).unwrap());
        std::iter::once(anchor).chain(right)
    }

    fn move_plan(
        &self,
        robot: Coordinate,
        direction: Direction,
    ) -> Option<Vec<(Coordinate, Cell)>> {
        use aoc_graph::{DfsEvent, DfsExt, from_neighbors};

        // A wide box is one vertex, keyed by its left half. `None` is a blocker.
        let dependencies = from_neighbors(|&anchor: &Option<Coordinate>| {
            anchor.into_iter().flat_map(|anchor| {
                self.footprint(anchor).filter_map(move |cell| {
                    let next = cell.try_move(direction);
                    let occupant = match next.and_then(|c| self.0.get(c)) {
                        None | Some(Cell::Wall) => return Some(None),
                        Some(Cell::Empty) => return None,
                        Some(Cell::RightBox) => next.unwrap().try_move(Direction::Left),
                        _ => next,
                    };
                    (occupant != Some(anchor)).then_some(occupant)
                })
            })
        });
        let mut moves = Vec::new();
        for event in dependencies.dfs(Some(robot)) {
            match event {
                DfsEvent::Discover(None) => return None,
                DfsEvent::Finish(Some(anchor)) => {
                    moves.extend(self.footprint(anchor).map(|c| (c, *self.0.get(c).unwrap())));
                }
                _ => {}
            }
        }
        Some(moves)
    }

    /// Tries to move the robot in the given direction, shifting any boxes in the direction if possible. Returns the robots new coordinate.
    fn try_move_robot(&mut self, robot_coordinate: Coordinate, direction: Direction) -> Coordinate {
        trace!("Move: {direction:?}");
        let Some(moves) = self.move_plan(robot_coordinate, direction) else {
            return robot_coordinate;
        };
        for &(coordinate, _) in &moves {
            *self.0.get_mut(coordinate).unwrap() = Cell::Empty;
        }
        for (coordinate, cell) in moves {
            *self
                .0
                .get_mut(coordinate.try_move(direction).unwrap())
                .unwrap() = cell;
        }
        trace!("{}", self);
        robot_coordinate.try_move(direction).unwrap()
    }

    /// Finds the coordinate of the robot.
    fn find_robot(&self) -> Option<Coordinate> {
        self.0
            .enumerate()
            .find(|(_, cell)| matches!(cell, Cell::Robot))
            .map(|(coord, _)| coord)
    }

    /// The Goods Positioning System (GPS) coordinate of a box is 100 times its distance from the top ede of the map plus its distance from the left edge of the map.
    fn gps_coordinates(&self) -> impl Iterator<Item = (Coordinate, usize)> + '_ {
        self.0
            .enumerate()
            .filter(|(_, cell)| matches!(cell, Cell::Box | Cell::LeftBox))
            .map(|(coord, _)| {
                let gps = 100 * coord.y + coord.x;
                (coord, gps)
            })
    }
}

#[derive(Debug, Clone, Copy)]
struct WarehouseDirection(Direction);

impl TryFrom<char> for WarehouseDirection {
    type Error = char;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '^' => Ok(Self(Direction::Up)),
            '>' => Ok(Self(Direction::Right)),
            'v' => Ok(Self(Direction::Down)),
            '<' => Ok(Self(Direction::Left)),
            _ => Err(value),
        }
    }
}

#[derive(Debug, Clone)]
struct Warehouse {
    grid: WarehouseGrid,
    moves: Vec<WarehouseDirection>,
}

impl Warehouse {
    /// Simulate all of the moves.
    fn simulate(&mut self) {
        let mut robot = self
            .grid
            .find_robot()
            .expect("There should be a robot in the grid");

        for WarehouseDirection(direction) in &self.moves {
            robot = self.grid.try_move_robot(robot, *direction);
        }
    }

    /// The sum of all GPS coordinates of all boxes in the warehouse.
    fn sum_box_gps(&self) -> usize {
        self.grid.gps_coordinates().map(|(_, gps)| gps).sum()
    }

    fn into_part2(self) -> Self {
        let cells = self
            .grid
            .0
            .into_cells()
            .into_iter()
            .map(|row| {
                row.into_iter()
                    .flat_map(|cell| match cell {
                        Cell::Wall => [Cell::Wall, Cell::Wall],
                        Cell::Box => [Cell::LeftBox, Cell::RightBox],
                        Cell::Empty => [Cell::Empty, Cell::Empty],
                        Cell::Robot => [Cell::Robot, Cell::Empty],
                        _ => unreachable!("Invalid cell in grid: {:?}", cell),
                    })
                    .collect()
            })
            .collect();

        let grid = WarehouseGrid(Grid::new(cells));
        Self {
            grid,
            moves: self.moves,
        }
    }
}

impl FromStr for Warehouse {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let line_break = if s.contains("\r\n") { "\r\n" } else { "\n" };
        let section_break = format!("{}{}", line_break, line_break);
        let (grid, moves) = s
            .split_once(section_break.as_str())
            .ok_or("Input does not contain a section break")?;

        let grid = WarehouseGrid::from_str(grid)?;
        let moves = moves
            .chars()
            .filter(|c| !c.is_whitespace())
            .map(WarehouseDirection::try_from)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|c| format!("Invalid character in moves: {}", c))?;

        Ok(Self { grid, moves })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wall_in_front_of_one_box_half_blocks_the_whole_push() {
        let input = "######\n#..#.#\n#.[].#\n#.@..#\n######\n";
        let mut grid = WarehouseGrid(Grid::new(
            input
                .lines()
                .map(|line| {
                    line.chars()
                        .map(|c| match c {
                            '[' => Cell::LeftBox,
                            ']' => Cell::RightBox,
                            _ => Cell::try_from(c).unwrap(),
                        })
                        .collect()
                })
                .collect(),
        ));
        let robot = grid.find_robot().unwrap();
        assert_eq!(grid.try_move_robot(robot, Direction::Up), robot);
        assert_eq!(grid.to_string(), input);
    }

    #[test]
    fn part1_example1() {
        let input = include_str!("../../data/examples/2024/15/1.txt");
        assert_eq!(10092, part1(input));
    }

    #[test]
    fn part1_example2() {
        let input = include_str!("../../data/examples/2024/15/2.txt");
        assert_eq!(2028, part1(input));
    }

    #[test]
    fn part2_example() {
        let input = include_str!("../../data/examples/2024/15/1.txt");
        assert_eq!(9021, part2(input));
    }

    #[test]
    fn example1() {
        let input = include_str!("../../data/examples/2024/15/1.txt");
        let mut warehouse = Warehouse::from_str(input).unwrap();
        warehouse.simulate();
        assert_eq!(
            r#"##########
#.O.O.OOO#
#........#
#OO......#
#OO@.....#
#O#.....O#
#O.....OO#
#O.....OO#
#OO....OO#
##########
"#,
            format!("{}", warehouse.grid)
        );
    }

    #[test]
    fn part1_example2_manual() {
        let input = include_str!("../../data/examples/2024/15/2.txt");
        let mut warehouse = Warehouse::from_str(input).unwrap();
        let grid = &mut warehouse.grid;

        // Initial state:
        let mut robot = grid
            .find_robot()
            .expect("There should be a robot in the grid");

        assert_eq!(Coordinate { x: 2, y: 2 }, robot);
        assert_eq!(
            r#"########
#..O.O.#
##@.O..#
#...O..#
#.#.O..#
#...O..#
#......#
########
"#,
            format!("{}", grid)
        );

        // Move <:
        robot = grid.try_move_robot(robot, Direction::Left);
        assert_eq!(Coordinate { x: 2, y: 2 }, robot);
        assert_eq!(
            r#"########
#..O.O.#
##@.O..#
#...O..#
#.#.O..#
#...O..#
#......#
########
"#,
            format!("{}", grid)
        );

        // Move ^:
        robot = grid.try_move_robot(robot, Direction::Up);
        assert_eq!(Coordinate { x: 2, y: 1 }, robot);
        assert_eq!(
            r#"########
#.@O.O.#
##..O..#
#...O..#
#.#.O..#
#...O..#
#......#
########
"#,
            format!("{}", grid)
        );

        // Move ^:
        robot = grid.try_move_robot(robot, Direction::Up);
        assert_eq!(Coordinate { x: 2, y: 1 }, robot);
        assert_eq!(
            r#"########
#.@O.O.#
##..O..#
#...O..#
#.#.O..#
#...O..#
#......#
########
"#,
            format!("{}", grid)
        );

        // Move >:
        robot = grid.try_move_robot(robot, Direction::Right);
        assert_eq!(Coordinate { x: 3, y: 1 }, robot);
        assert_eq!(
            r#"########
#..@OO.#
##..O..#
#...O..#
#.#.O..#
#...O..#
#......#
########
"#,
            format!("{}", grid)
        );

        // Move >:
        robot = grid.try_move_robot(robot, Direction::Right);
        assert_eq!(Coordinate { x: 4, y: 1 }, robot);
        assert_eq!(
            r#"########
#...@OO#
##..O..#
#...O..#
#.#.O..#
#...O..#
#......#
########
"#,
            format!("{}", grid)
        );

        // Move >:
        robot = grid.try_move_robot(robot, Direction::Right);
        assert_eq!(Coordinate { x: 4, y: 1 }, robot);
        assert_eq!(
            r#"########
#...@OO#
##..O..#
#...O..#
#.#.O..#
#...O..#
#......#
########
"#,
            format!("{}", grid)
        );

        // Move: v:
        robot = grid.try_move_robot(robot, Direction::Down);
        assert_eq!(Coordinate { x: 4, y: 2 }, robot);
        assert_eq!(
            r#"########
#....OO#
##..@..#
#...O..#
#.#.O..#
#...O..#
#...O..#
########
"#,
            format!("{}", grid)
        );

        // Move: v:
        robot = grid.try_move_robot(robot, Direction::Down);
        assert_eq!(Coordinate { x: 4, y: 2 }, robot);
        assert_eq!(
            r#"########
#....OO#
##..@..#
#...O..#
#.#.O..#
#...O..#
#...O..#
########
"#,
            format!("{}", grid)
        );

        // Move: <:
        robot = grid.try_move_robot(robot, Direction::Left);
        assert_eq!(Coordinate { x: 3, y: 2 }, robot);
        assert_eq!(
            r#"########
#....OO#
##.@...#
#...O..#
#.#.O..#
#...O..#
#...O..#
########
"#,
            format!("{}", grid)
        );

        // Move: v:
        robot = grid.try_move_robot(robot, Direction::Down);
        assert_eq!(Coordinate { x: 3, y: 3 }, robot);
        assert_eq!(
            r#"########
#....OO#
##.....#
#..@O..#
#.#.O..#
#...O..#
#...O..#
########
"#,
            format!("{}", grid)
        );

        // Move: >:
        robot = grid.try_move_robot(robot, Direction::Right);
        assert_eq!(Coordinate { x: 4, y: 3 }, robot);
        assert_eq!(
            r#"########
#....OO#
##.....#
#...@O.#
#.#.O..#
#...O..#
#...O..#
########
"#,
            format!("{}", grid)
        );

        // Move: >:
        robot = grid.try_move_robot(robot, Direction::Right);
        assert_eq!(Coordinate { x: 5, y: 3 }, robot);
        assert_eq!(
            r#"########
#....OO#
##.....#
#....@O#
#.#.O..#
#...O..#
#...O..#
########
"#,
            format!("{}", grid)
        );

        // Move: v:
        robot = grid.try_move_robot(robot, Direction::Down);
        assert_eq!(Coordinate { x: 5, y: 4 }, robot);
        assert_eq!(
            r#"########
#....OO#
##.....#
#.....O#
#.#.O@.#
#...O..#
#...O..#
########
"#,
            format!("{}", grid)
        );

        // Move: <:
        robot = grid.try_move_robot(robot, Direction::Left);
        assert_eq!(Coordinate { x: 4, y: 4 }, robot);
        assert_eq!(
            r#"########
#....OO#
##.....#
#.....O#
#.#O@..#
#...O..#
#...O..#
########
"#,
            format!("{}", grid)
        );

        // Move: <:
        robot = grid.try_move_robot(robot, Direction::Left);
        assert_eq!(Coordinate { x: 4, y: 4 }, robot);
        assert_eq!(
            r#"########
#....OO#
##.....#
#.....O#
#.#O@..#
#...O..#
#...O..#
########
"#,
            format!("{}", grid)
        );
    }

    #[test]
    fn part2_example3_manual() {
        let input = include_str!("../../data/examples/2024/15/3.txt");
        let mut warehouse = Warehouse::from_str(input).unwrap().into_part2();
        let grid = &mut warehouse.grid;

        // Initial state:
        let mut robot = grid
            .find_robot()
            .expect("There should be a robot in the grid");

        assert_eq!(Coordinate { x: 10, y: 3 }, robot);
        assert_eq!(
            r#"##############
##......##..##
##..........##
##....[][]@.##
##....[]....##
##..........##
##############
"#,
            format!("{}", grid)
        );

        // Move: <:
        robot = grid.try_move_robot(robot, Direction::Left);
        assert_eq!(Coordinate { x: 9, y: 3 }, robot);
        assert_eq!(
            r#"##############
##......##..##
##..........##
##...[][]@..##
##....[]....##
##..........##
##############
"#,
            format!("{}", grid)
        );

        // Move: v:
        robot = grid.try_move_robot(robot, Direction::Down);
        assert_eq!(Coordinate { x: 9, y: 4 }, robot);
        assert_eq!(
            r#"##############
##......##..##
##..........##
##...[][]...##
##....[].@..##
##..........##
##############
"#,
            format!("{}", grid)
        );

        // Move: v:
        robot = grid.try_move_robot(robot, Direction::Down);
        assert_eq!(Coordinate { x: 9, y: 5 }, robot);
        assert_eq!(
            r#"##############
##......##..##
##..........##
##...[][]...##
##....[]....##
##.......@..##
##############
"#,
            format!("{}", grid)
        );

        // Move: <:
        robot = grid.try_move_robot(robot, Direction::Left);
        assert_eq!(Coordinate { x: 8, y: 5 }, robot);
        assert_eq!(
            r#"##############
##......##..##
##..........##
##...[][]...##
##....[]....##
##......@...##
##############
"#,
            format!("{}", grid)
        );

        // Move: <:
        robot = grid.try_move_robot(robot, Direction::Left);
        assert_eq!(Coordinate { x: 7, y: 5 }, robot);
        assert_eq!(
            r#"##############
##......##..##
##..........##
##...[][]...##
##....[]....##
##.....@....##
##############
"#,
            format!("{}", grid)
        );

        // Move: ^:
        robot = grid.try_move_robot(robot, Direction::Up);
        assert_eq!(Coordinate { x: 7, y: 4 }, robot);
        assert_eq!(
            r#"##############
##......##..##
##...[][]...##
##....[]....##
##.....@....##
##..........##
##############
"#,
            format!("{}", grid)
        );

        // Move: ^:
        robot = grid.try_move_robot(robot, Direction::Up);
        assert_eq!(Coordinate { x: 7, y: 4 }, robot);
        assert_eq!(
            r#"##############
##......##..##
##...[][]...##
##....[]....##
##.....@....##
##..........##
##############
"#,
            format!("{}", grid)
        );

        // Move: <:
        robot = grid.try_move_robot(robot, Direction::Left);
        assert_eq!(Coordinate { x: 6, y: 4 }, robot);
        assert_eq!(
            r#"##############
##......##..##
##...[][]...##
##....[]....##
##....@.....##
##..........##
##############
"#,
            format!("{}", grid)
        );

        // Move: <:
        robot = grid.try_move_robot(robot, Direction::Left);
        assert_eq!(Coordinate { x: 5, y: 4 }, robot);
        assert_eq!(
            r#"##############
##......##..##
##...[][]...##
##....[]....##
##...@......##
##..........##
##############
"#,
            format!("{}", grid)
        );

        // Move: ^:
        robot = grid.try_move_robot(robot, Direction::Up);
        assert_eq!(Coordinate { x: 5, y: 3 }, robot);
        assert_eq!(
            r#"##############
##......##..##
##...[][]...##
##...@[]....##
##..........##
##..........##
##############
"#,
            format!("{}", grid)
        );

        // Move: ^:
        robot = grid.try_move_robot(robot, Direction::Up);
        assert_eq!(Coordinate { x: 5, y: 2 }, robot);
        assert_eq!(
            r#"##############
##...[].##..##
##...@.[]...##
##....[]....##
##..........##
##..........##
##############
"#,
            format!("{}", grid)
        );
    }
}
