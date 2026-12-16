use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::DisableMouseCapture,
    execute, queue,
    style::{Color, Print, ResetColor, SetBackgroundColor, SetForegroundColor},
    terminal::{size, Clear, ClearType, LeaveAlternateScreen},
};

use std::{
    cmp::min,
    fmt::Error,
    io::{self, stdout, BufWriter, Write},
    thread::sleep,
    time::Duration,
    todo,
};

use crate::{random::get_shuffled, sorting::SortAlgoType::Stalin};
use crate::sorting::SortAlgoType;
use crate::sorting::{EmitSortStates, SortState};

pub struct SortRenderer {
    outbuff: BufWriter<io::Stdout>,
    cursor: [u16; 2],
    bg: Color,
    fg: Color,
}

impl SortRenderer {
    pub fn new() -> Self {
        SortRenderer {
            outbuff: BufWriter::with_capacity(1024 * 1024, stdout()),
            cursor: [0, 0],
            bg: Color::Reset,
            fg: Color::Blue,
        }
    }

    pub fn mov_cursor(&mut self, pos: &[u16; 2]) {
        self.cursor = *pos;
    }

    pub fn set_bg(&mut self, new: Color) {
        self.bg = new;
    }

    pub fn set_fg(&mut self, new: Color) {
        self.fg = new;
    }

    pub fn draw(&mut self, sym: &String) -> io::Result<()> {
        queue!(
            self.outbuff,
            MoveTo(self.cursor[0], self.cursor[1]),
            SetForegroundColor(self.fg),
            SetBackgroundColor(self.bg),
            Print(sym)
        )?;
        Ok(())
    }

    pub fn draw_column(
        &mut self,
        bottom: &[u16; 2],
        height: u16,
        master_height: &u16,
    ) -> io::Result<()> {
        let square = &String::from("*");
        self.mov_cursor(bottom);

        let [x, y] = *bottom;

        for i in 0..*master_height {
            self.mov_cursor(&[x, y - i]);
            // clear the column
            self.draw(&String::from("  "))?;
        }

        for i in 0..height {
            self.mov_cursor(&[x, y - i]);
            self.draw(&square)?;
        }
        self.mov_cursor(&[x, y - height]);
        self.draw(&String::from(height.to_string()))?;
        Ok(())
    }

    pub fn visualize_sorting(&mut self, sort: SortAlgoType, dur: Duration) -> io::Result<()> {
        self.clear()?;
        self.hide_cursor()?;

        let (w, h) = size()?;
        self.mov_cursor(&[0, h]);
        self.draw(&String::from(sort.name()))?;

        let arr: &mut Vec<u16> = &mut vec![];
        match get_shuffled(w / 2, h - 4) {
            Ok(v) => *arr = v,
            Err(e) => panic!(),
        }
        let states = sort.emit(arr);
        for state in states {
            if matches!(sort, Stalin) {
                self.clear()?;
                self.mov_cursor(&[0, h]);
                self.draw(&String::from("StalinSort"))?;
            }
            self.draw_sortstate(&state)?;
            self.outbuff.flush()?;
            sleep(dur);
        }

        self.reset_term()?;

        Ok(())
    }

    pub fn draw_sortstate(&mut self, state: &SortState) -> io::Result<()> {
        let veclen = state.curvec.len();
        let redidx;
        let master_h = state.curvec.iter().max().unwrap() + 1;
        match state.curindex {
            Some(curidx) => {
                redidx = curidx;
            }
            None => {
                redidx = veclen + 1;
            }
        }
        for i in 0..veclen {
            let h = state.curvec.get(i).unwrap();
            let pos: [u16; 2] = [i as u16 * 2, master_h];
            if redidx == i {
                self.set_fg(Color::Red);
            } else {
                self.set_fg(Color::DarkGreen);
            }

            self.draw_column(&pos, *h, &master_h)?;
        }
        Ok(())
    }

    pub fn clear(&mut self) -> io::Result<()> {
        execute!(self.outbuff, Clear(ClearType::All))?;
        Ok(())
    }

    pub fn hide_cursor(&mut self) -> io::Result<()> {
        execute!(self.outbuff, Hide)?;
        Ok(())
    }

    pub fn reset_term(&mut self) -> io::Result<()> {
        execute!(
            self.outbuff,
            ResetColor,
            Show,
            DisableMouseCapture,
            LeaveAlternateScreen
        )?;
        Ok(())
    }
}
