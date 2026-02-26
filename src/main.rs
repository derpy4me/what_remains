use anyhow::Result;
use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Frame, Terminal, backend::CrosstermBackend};
use std::io::Stdout;
use ratatui::layout::{Constraint, Layout};
use ratatui::widgets::Paragraph;

// --- Tile Types ---
#[derive(Clone)]
enum TileType {
    Floor,
    Wall,
    Stairs,
    Door,
    Trap,
    Ladder,
    Water,
    Lava,
    Player,
}

impl TileType {
    pub fn to_char(&self) -> char {
        match *self {
            TileType::Floor => '.',
            TileType::Wall => '#',
            TileType::Stairs => 'S',
            TileType::Door => 'D',
            TileType::Trap => 'X',
            TileType::Ladder => '^',
            TileType::Water => 'W',
            TileType::Lava => 'L',
            TileType::Player => '@',
        }
    }
}

// --- Player ---
struct Player {
    // TODO(human): add x and y position fields — use i32, not usize
    // Movement involves subtraction, which panics with usize if the value is 0
    x: i32,
    y: i32,
}

impl Player {
    // TODO(human): implement Player::new(x: i32, y: i32) -> Self
    // Start the player at position (1, 1) — one tile inside the wall border
    fn new(x: i32, y: i32) -> Self {
        Player { x, y }
    }

    fn get_player_index(&self, map_width: usize) -> usize {
        self.y as usize * map_width + self.x as usize
    }
}

// --- Map ---
// Stores the dungeon as a flat Vec<TileType>.
// Index formula: tiles[y * width + x]
struct Map {
    tiles: Vec<TileType>,
    width: usize,
    height: usize,
}

impl Map {
    pub fn new(width: usize, height: usize) -> Self {
        let mut tiles = vec![TileType::Floor; width * height];
        for y in 0..height {
            for x in 0..width {
                let index = y * width + x;
                if x == 0 || x == width - 1 || y == 0 || y == height - 1 {
                    tiles[index] = TileType::Wall;
                }
            }
        }
        Map { tiles, width, height }

    }

    pub fn get_index_from_2d_coord(&self, x_coord: usize, y_coord: usize) -> usize {
        x_coord * self.width + y_coord
    }
}

fn main() -> Result<()> {
    enable_raw_mode()?;
    let mut stdout = std::io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let result = run(&mut terminal);

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;

    result
}


fn try_move(player: &mut Player, dx: i32, dy: i32, map: &Map) {
    // TODO(human): implement player movement with wall collision
    //
    // Compute the tile the player wants to move into:
    //   new_x = player.x + dx
    //   new_y = player.y + dy
    //
    // Convert to a map index (cast to usize):
    //   index = new_y as usize * map.width + new_x as usize
    //
    // Check the tile at that index — if it is NOT a Wall, update player.x and player.y
    // Hint: use a match or if let on map.tiles[index]
    // Hint: TileType::Wall is the only tile you need to block
    let new_x = player.x + dx;
    let new_y = player.y + dy;
    let index = map.get_index_from_2d_coord(new_x as usize, new_y as usize);
    match map.tiles[index] {
        TileType::Wall => {}
        _ => {player.x += dx; player.y += dy;},
    }
}

fn run(terminal: &mut Terminal<CrosstermBackend<Stdout>>) -> Result<()> {
    let map = Map::new(40, 20);
    let mut player = Player::new(1, 1);

    loop {
        terminal.draw(|frame| ui(frame, &map, &player))?;

        match event::read()? {
            Event::Key(key) => match key.code {
                KeyCode::Char('q') => return Ok(()),
                // TODO(human): add arrow key arms that call try_move()
                // KeyCode::Up    → dy = -1
                // KeyCode::Down  → dy =  1
                // KeyCode::Left  → dx = -1
                // KeyCode::Right → dx =  1
                KeyCode::Left => try_move(&mut player, -1, 0, &map),
                KeyCode::Right => try_move(&mut player, 1, 0, &map),
                KeyCode::Up => try_move(&mut player, 0, -1, &map),
                KeyCode::Down => try_move(&mut player, 0, 1, &map),
                _ => {}
            },
            _ => {}
        }
    }
}

fn ui(frame: &mut Frame, map: &Map, player: &Player) {
    // TODO(human): split the screen into a title bar and map area, then render both
    //
    // Step 1: Create a layout that splits frame.area() vertically into two regions:
    //   - areas[0]: title bar, exactly 1 row tall  (Constraint::Length(1))
    //   - areas[1]: map area, takes the rest        (Constraint::Min(0))
    //
    // Use: Layout::vertical([...]).split(frame.area())
    // Import needed: use ratatui::layout::{Constraint, Layout};
    //
    // Step 2: Render Paragraph::new("What Remains") into areas[0]
    //
    // Step 3: Render the map paragraph into areas[1] instead of frame.area()
    let areas = Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).split(frame.area());
    frame.render_widget(Paragraph::new("What Remains"), areas[0]);

    let mut tiles = String::new();
    for y in 0..map.height {
        for x in 0..map.width {
            let index = map.get_index_from_2d_coord(x, y);
            if index == player.get_player_index(map.width) {
                tiles += &TileType::Player.to_char().to_string();
            } else {
                tiles += &map.tiles[index].to_char().to_string();
            }
        }
        tiles += &"\n";
    }
    frame.render_widget(Paragraph::new(tiles.as_str()), areas[1]);
}
