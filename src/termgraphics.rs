use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::DisableMouseCapture,
    execute, queue,
    style::{Color, Print, ResetColor, SetBackgroundColor, SetForegroundColor},
    terminal::{Clear, ClearType, LeaveAlternateScreen, size},
};

use std::{
    io::{self, BufWriter, Write, stdout},
    thread::sleep,
    time::Duration,
};

use crate::sorting::SortAlgoType;
use crate::sorting::{EmitSortStates, SortState};
use crate::{random::get_shuffled, sorting::SortAlgoType::Stalin};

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
        clear: bool,
    ) -> io::Result<()> {
        let square = &String::from("*");
        self.mov_cursor(bottom);

        let [x, y] = *bottom;

        if clear {
            for i in 0..*master_height {
                self.mov_cursor(&[x, y - i]);
                // clear the column
                self.draw(&String::from("  "))?;
            }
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
        // draw the first state
        self.draw_sortstate(&states[0], None)?;
        for i in 1..states.len() {
            if matches!(sort, Stalin) {
                self.clear()?;
                self.mov_cursor(&[0, h]);
                self.draw(&String::from("StalinSort"))?;
            }
            let prev = &states[i - 1];
            let cur = &states[i];
            if cur.curvec.len() != prev.curvec.len() {
                self.draw_sortstate(cur, None)?;
            } else {
                self.draw_sortstate(cur, Some(prev))?;
            }

            self.outbuff.flush()?;
            sleep(dur);
        }

        self.reset_term()?;

        Ok(())
    }

    pub fn draw_sortstate(
        &mut self,
        state: &SortState,
        prev: Option<&SortState>,
    ) -> io::Result<()> {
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
            let curh = state.curvec.get(i).unwrap();
            let prevh = match prev {
                Some(prevst) => prevst.curvec.get(i).unwrap(),
                None => &(0 as u16),
            };

            let prevred = match prev {
                Some(prevst) => prevst.curindex,
                None => None,
            };

            let pos: [u16; 2] = [i as u16 * 2, master_h];
            let red: bool = redidx == i;
            if red {
                self.set_fg(Color::Red);
            } else {
                self.set_fg(Color::DarkGreen);
            }

            if *prevh == 0 || red || *prevh != *curh {
                self.draw_column(&pos, *curh, &master_h, true)?;
            } else {
                if let Some(prev_redidx) = prevred {
                    // if the column was red,
                    if prev_redidx == i {
                        // redraw but don't clear
                        self.draw_column(&pos, *curh, &master_h, false)?;
                    }
                }
            }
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
