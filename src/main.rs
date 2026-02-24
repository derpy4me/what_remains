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
}

impl TileType {
    pub fn to_char(&self) -> char {
        match *self {
            TileType::Floor => '.',
            TileType::Wall => '#',
            TileType::Stairs => 'S',
            TileType::Door => 'D',
            TileType::Trap => 'X',
            TileType::Ladder => '@',
            TileType::Water => 'W',
            TileType::Lava => 'L',
        }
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

fn run(terminal: &mut Terminal<CrosstermBackend<Stdout>>) -> Result<()> {
    // Create the map once before the loop — it owns its tile data for the whole session
    let map = Map::new(40, 20);

    loop {
        // Capture map by reference in the closure so ui() can read it each frame
        terminal.draw(|frame| ui(frame, &map))?;

        match event::read()? {
            Event::Key(key) => match key.code {
                KeyCode::Char('q') => return Ok(()),
                _ => {}
            },
            _ => {}
        }
    }
}

fn ui(frame: &mut Frame, map: &Map) {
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
            let index = y * map.width + x;
            tiles += &map.tiles[index].to_char().to_string();
        }
        tiles += &"\n";
    }
    frame.render_widget(Paragraph::new(tiles.as_str()), areas[1]);
}
