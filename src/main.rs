use anyhow::Result;
use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use rand::RngExt;
use ratatui::layout::{Constraint, Layout};
use ratatui::widgets::Paragraph;
use ratatui::{Frame, Terminal, backend::CrosstermBackend};
use std::io::Stdout;
use std::cmp::{max, min};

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
    pub fn to_str(&self) -> &str {
        match *self {
            TileType::Floor => ".",
            TileType::Wall => "#",
            TileType::Stairs => "S",
            TileType::Door => "D",
            TileType::Trap => "X",
            TileType::Ladder => "^",
            TileType::Water => "~",
            TileType::Lava => "L",
        }
    }
}

#[derive(Clone)]
enum EntityType {
    Player,
}

impl EntityType {
    pub fn to_str(&self) -> &str {
        match *self {
            EntityType::Player => "@",
        }
    }
}

// --- Player ---
struct Player {
    x: i32,
    y: i32,
}

impl Player {
    fn new(x: i32, y: i32) -> Self {
        Player { x, y }
    }

    fn get_player_index(&self, map_width: usize) -> usize {
        self.y as usize * map_width + self.x as usize
    }
}

// --- Room ---
// A rectangle representing a room's position and size on the map.
struct Rect {
    x: usize,
    y: usize,
    width: usize,
    height: usize,
}

impl Rect {
    fn new(x: usize, y: usize, width: usize, height: usize) -> Self {
        Rect { x, y, width, height }
    }

    fn center(&self) -> (usize, usize) {
        let x = self.x + self.width / 2;
        let y = self.y + self.height / 2;

        (x, y)
    }
}

// --- Map ---
struct Map {
    tiles: Vec<TileType>,
    width: usize,
    height: usize,
    rooms: Vec<Rect>, // generated rooms — used for player spawn, monsters, items later
}

impl Map {
    pub fn new(width: usize, height: usize) -> Self {
        // Start with all walls — rooms will be carved out below
        let tiles = vec![TileType::Wall; width * height];
        let rooms = Vec::new();
        let mut map = Map {
            tiles,
            width,
            height,
            rooms,
        };

        // Generation settings
        let max_rooms = 8;
        let min_room_size = 4;
        let max_room_size = 10;

        let mut rng = rand::rng();

        // TODO(human): generate rooms
        //
        // Loop max_rooms times. Each iteration:
        //   1. Pick random width and height using rng.gen_range(min_room_size..max_room_size)
        //   2. Pick random x and y so the room fits inside the map (leave 1 tile border)
        //      x range: 1..map.width - room_width - 1
        //      y range: 1..map.height - room_height - 1
        //   3. Create a Rect with those values
        //   4. Call map.carve_room(&room) to carve it out
        //   5. If map.rooms is not empty, call map.carve_corridor() to connect to the previous room
        //   6. Push the room into map.rooms

        for _ in 0..max_rooms {
            let height = rng.random_range(min_room_size..max_room_size);
            let width = rng.random_range(min_room_size..max_room_size);
            let map_x = rng.random_range(1..map.width - width - 1);
            let map_y = rng.random_range(1..map.height - height - 1);
            let room_rect = Rect::new(map_x, map_y, width, height);
            map.carve_room(&room_rect);
            if !map.rooms.is_empty() {
                map.carve_corridor(
                    map.rooms.last().unwrap().center(),
                    room_rect.center(),
                );
            }
            map.rooms.push(room_rect);
        }

        map
    }

    fn carve_room(&mut self, room: &Rect) {
        // TODO(human): set every tile inside the room to Floor
        //
        // Loop y from room.y to room.y + room.height
        // Loop x from room.x to room.x + room.width
        // Set the tile at (x, y) to TileType::Floor using get_index_from_2d_coord
        for x in room.x..(room.x + room.width) {
            for y in room.y..(room.y + room.height) {
                let index = self.get_index_from_2d_coord(x, y);
                self.tiles[index] = TileType::Floor;
            }
        }
    }

    fn carve_corridor(&mut self, from: (usize, usize), to: (usize, usize)) {
        for x in min(from.0, to.0)..=max(to.0, from.0) {
            let index = self.get_index_from_2d_coord(x, to.1);
            self.tiles[index] = TileType::Floor;
        }
        for y in min(from.1, to.1)..=max(to.1, from.1) {
            let index = self.get_index_from_2d_coord(from.0, y);
            self.tiles[index] = TileType::Floor;
        }
    }

    pub fn get_index_from_2d_coord(&self, x_coord: usize, y_coord: usize) -> usize {
        y_coord * self.width + x_coord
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
    let new_x = player.x + dx;
    let new_y = player.y + dy;
    let index = map.get_index_from_2d_coord(new_x as usize, new_y as usize);
    match map.tiles[index] {
        TileType::Wall => {}
        _ => {
            player.x += dx;
            player.y += dy;
        }
    }
}

fn run(terminal: &mut Terminal<CrosstermBackend<Stdout>>) -> Result<()> {
    let map = Map::new(40, 20);
    // Place player at the center of the first generated room
    let (px, py) = map.rooms[0].center();
    let mut player = Player::new(px as i32, py as i32);

    loop {
        terminal.draw(|frame| ui(frame, &map, &player))?;

        match event::read()? {
            Event::Key(key) => match key.code {
                KeyCode::Char('q') => return Ok(()),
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
    let areas = Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).split(frame.area());
    frame.render_widget(Paragraph::new("What Remains"), areas[0]);

    let mut tiles = String::new();
    for y in 0..map.height {
        for x in 0..map.width {
            let index = map.get_index_from_2d_coord(x, y);
            if index == player.get_player_index(map.width) {
                tiles += EntityType::Player.to_str();
            } else {
                tiles += map.tiles[index].to_str();
            }
        }
        tiles += &"\n";
    }
    frame.render_widget(Paragraph::new(tiles.as_str()), areas[1]);
}
