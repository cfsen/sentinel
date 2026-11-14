use std::{collections::VecDeque, io};

use chrono::{DateTime, Local};
use crossterm::event::EventStream;
use futures::StreamExt;
use ratatui::{
    DefaultTerminal,
    Frame,
    crossterm::event::{
        Event,
        KeyCode,
        KeyEvent,
        KeyEventKind
    },
    style::Stylize,
    symbols::border,
    text::{
        Line, Text
    },
    widgets::{
        Block, Paragraph, Widget
    }
};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use crate::{app::ds::ThreadMessage, natpmpc::{ds::{NATPMPMessage, NATPMPResult}, errors::NATPMPError}};

#[derive(Debug)]
struct LogEntity {
    time: DateTime<Local>,
    data: LogEntityData,
    line: Line<'static>,
}
impl From<NATPMPError> for LogEntity {
    fn from(value: NATPMPError) -> Self {
        let time = Local::now();
        let line = Line::from(vec![
            time.format("%Y-%m-%d %H:%M:%S ").to_string().into(),
            "FAIL".into(),
        ]);
        Self {
            time,
            data: LogEntityData::Failure(value),
            line,
        }
    }
}
impl From<NATPMPResult> for LogEntity {
    fn from(value: NATPMPResult) -> Self {
        let time = Local::now();

        let port = match value.port {
            Some(p) => p.to_string(),
            None => "(no port)".to_string(),
        };

        let ip = match value.public_ip {
            Some(ref i) => i.to_string(),
            None => "(no ip)".to_string(),
        };

        let line = Line::from(vec![
            time.format("%Y-%m-%d %H:%M:%S ").to_string().into(),
            "OK ".into(),
            ip.into(),
            ":".into(),
            port.into(),
        ]);
        Self {
            time,
            data: LogEntityData::Success(value),
            line,
        }
    }
}


#[derive(Debug)]
enum LogEntityData {
    Success(NATPMPResult),
    Failure(NATPMPError),
}

#[derive(Debug, Default)]
struct AppData {
    total_failure_count: i32,
    event_log: VecDeque<LogEntity>,

    current_port: String,
    current_pub_ip: String,
    current_gw: String,
    current_epoch: String,
}

#[derive(Debug, Default)]
pub struct App {
    exit: bool,
    ndata: AppData,
}
impl App {
    pub async fn run(
        &mut self,
        terminal: &mut DefaultTerminal,
        nat_tx: UnboundedSender<ThreadMessage>, 
        mut app_rx: UnboundedReceiver<ThreadMessage>
    ) -> io::Result<()> {
        let mut event_stream = EventStream::new();

        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;

            tokio::select! {
                maybe_event = event_stream.next() => {
                    match maybe_event {
                        Some(Ok(Event::Key(key))) => {
                            if key.kind == KeyEventKind::Press {
                                self.handle_key_event(key);
                            }
                        }
                        Some(Err(e)) => return Err(e),
                        _ => {}
                    }
                }
                Some(msg) = app_rx.recv() => {
                    match msg {
                        ThreadMessage::NATPMP(natpmpmessage) => self.handle_natpmp_msg(natpmpmessage),
                        _ => {},
                    }
                }
            }
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }

    fn handle_natpmp_msg(&mut self, msg: NATPMPMessage) {
        match msg {
            NATPMPMessage::Result(natpmpresult) => {
                self.ndata.current_port = nat_res_to_string(&natpmpresult.port);
                self.ndata.current_pub_ip = nat_res_to_string(&natpmpresult.public_ip);
                self.ndata.current_gw = nat_res_to_string(&natpmpresult.gateway);
                self.ndata.current_epoch = nat_res_to_string(&natpmpresult.epoch);

                self.ndata.event_log.push_back(LogEntity::from(natpmpresult));
                if self.ndata.event_log.len() >= 200 {
                    self.ndata.event_log.pop_front();
                }
                log::debug!("PMP SUCC");
            },
            NATPMPMessage::Error(natpmperror) => {
                self.ndata.event_log.push_back(LogEntity::from(natpmperror));
                if self.ndata.event_log.len() >= 200 {
                    self.ndata.event_log.pop_front();
                }
                log::debug!("PMP ERROR");
            },
            NATPMPMessage::FailureCount(i) => {
                self.ndata.total_failure_count += i;
            },
            NATPMPMessage::ErrorProcessCall => {
                // TODO: critical, terminate
                log::debug!("ERROR PROC CALL");
            },
            NATPMPMessage::Undefined => {
                // TODO: remove key
                log::debug!("ERROR UNDEFINED");
            },
        }
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Char('q') => self.exit(),
            // KeyCode::Left => self.decrement_counter(),
            // KeyCode::Right => self.increment_counter(),
            _ => {}
        }
    }

    fn exit(&mut self) {
        self.exit = true;
    }
}
impl Widget for &App {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized {
            let title = Line::from(" Sentinel ".bold());
            let instructions = Line::from(vec![
                " Events ".into(),
                "<e>".blue().bold(),
                " Status ".into(),
                "<s>".blue().bold(),
                " Reserve port ".into(),
                "<r>".blue().bold(),
                " Quit ".into(),
                "<q> ".blue().bold(),
            ]);
            let block = Block::bordered()
                .title(title.centered())
                .title_bottom(instructions.centered())
                .border_set(border::ROUNDED);

            let lines = self.ndata.event_log.iter().map(|l| l.line.clone()).collect::<Vec<Line>>();
            let text = Text::from(lines);

            Paragraph::new(text)
                // .centered()
                .block(block)
                .render(area, buf);
    }
}

fn nat_res_to_string<T: std::fmt::Display>(opt: &Option<T>) -> String {
    match opt {
        Some(val) => val.to_string(),
        None => "None".to_string(),
    }
}
