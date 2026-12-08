use std::thread::sleep;
use std::time::Duration;

struct Timer {
    minutes: u64,
    milliseconds: u16,
    seconds: u8,
}

impl Timer {
    fn new() -> Timer {
        Timer {
            minutes: 0,
            milliseconds: 0,
            seconds: 0,
        }
    }
    fn add_minute(&mut self) {
        self.minutes += 1
    }

    fn add_second(&mut self) {
        if self.seconds == 59 {
            self.add_minute();
            self.seconds = 0;
            return;
        }
        self.seconds += 1;
    }
    fn add_ms(&mut self) {
        if self.milliseconds == 999 {
            self.add_second();
            self.milliseconds = 0;
            return;
        }
        self.milliseconds += 1
    }
    fn print(&self) -> String {
        let seconds = match self.seconds {
            0..10 => format!("0{}", self.seconds),
            _ => format!("{}", self.seconds),
        };
        let milliseconds = match self.milliseconds {
            0..10 => format!("0{}", self.milliseconds),
            10..100 => format!("{}", self.milliseconds),
            100..=1000 => format!("{}", self.milliseconds),
            _ => format!("{}", self.milliseconds),
        };
        let minutes = self.minutes;

        format!("{minutes}:{seconds}.{milliseconds}")
    }
}

fn main() {
    let mut timer = Timer::new();
    loop {
        sleep(Duration::from_millis(1));
        timer.add_ms();
        print!("\r{}\r", timer.print());
    }
}
