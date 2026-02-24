use anyhow::Result;
use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Frame, Terminal, backend::CrosstermBackend};
use std::io::Stdout;
use ratatui::widgets::Paragraph;

fn main() -> Result<()> {
    // --- Terminal Setup ---
    // Raw mode: keypresses go directly to our app instead of the shell.
    // Alternate screen: we get a clean buffer; the shell history is preserved on exit.
    enable_raw_mode()?;
    let mut stdout = std::io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Run the app, capture any error so we can still clean up
    let result = run(&mut terminal);

    // --- Terminal Teardown ---
    // This runs whether run() succeeded or failed.
    // A TUI that doesn't restore the terminal on exit is a broken TUI.
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;

    result
}

fn run(terminal: &mut Terminal<CrosstermBackend<Stdout>>) -> Result<()> {
    // TODO(human): implement the main loop
    //
    // Each iteration should:
    //   1. Draw the current frame by calling terminal.draw() with our ui() function
    //   2. Read the next input event with event::read()
    //   3. If it's a KeyEvent with KeyCode::Char('q'), return Ok(()) to exit
    //
    // Hint: terminal.draw() takes a closure: |frame| ui(frame)
    // Hint: match on event::read()? to get Event::Key(key), then check key.code

    loop {
        let _frame = terminal.draw(|frame| ui(frame))?;
        match event::read()? {
            Event::Key(key) => match key.code {
                KeyCode::Char('q') => return Ok(()),
                _ => {}
            },
            _ => {}
        }
    }
}

fn ui(frame: &mut Frame) {
    // TODO(human): render something so we know the app is alive
    //
    // For now, just render a centered paragraph with the game title.
    // You'll need: ratatui::widgets::Paragraph, ratatui::widgets::block::Block
    // and ratatui::text::Line or just a string.
    //
    // frame.area() gives you the full terminal rectangle to render into.
    // frame.render_widget(widget, area) puts it on screen.
    //
    // Even a plain Paragraph::new("What Remains") rendered into frame.area() is enough.

    frame.render_widget(Paragraph::new("What Remains"), frame.area());
}
