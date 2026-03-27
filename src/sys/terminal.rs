use libc::{
    ECHO, ICANON, ICRNL, IEXTEN, ISIG, IXON, OPOST, STDIN_FILENO, TCSAFLUSH, VMIN, VTIME,
    tcgetattr, tcsetattr, termios,
};
use std::io::{self};

pub struct Terminal {
    original_termios: termios,
}

impl Terminal {
    pub fn new() -> io::Result<Self> {
        unsafe {
            let mut term: termios = std::mem::zeroed();
            if tcgetattr(STDIN_FILENO, &mut term) == -1 {
                return Err(io::Error::last_os_error());
            }
            Ok(Terminal {
                original_termios: term,
            })
        }
    }

    pub fn enable_raw_mode(&self) -> io::Result<()> {
        unsafe {
            let mut raw = self.original_termios;

            raw.c_lflag &= !(ECHO | ICANON | IEXTEN | ISIG);
            raw.c_iflag &= !(IXON | ICRNL);
            // raw.c_oflag &= !(OPOST);
            raw.c_cc[VMIN] = 0;
            raw.c_cc[VTIME] = 1;
            if tcsetattr(STDIN_FILENO, TCSAFLUSH, &raw) == -1 {
                return Err(io::Error::last_os_error());
            }
        }
        Ok(())
    }

    pub fn restore(&self) -> io::Result<()> {
        unsafe {
            if tcsetattr(STDIN_FILENO, TCSAFLUSH, &self.original_termios) == -1 {
                return Err(io::Error::last_os_error());
            }
        }
        Ok(())
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        let _ = self.restore();
    }
}
