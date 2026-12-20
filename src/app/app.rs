use std::{collections::VecDeque, io};

use chrono::{DateTime, Local};
use crossterm::event::EventStream;
use futures::StreamExt;
use ratatui::{
    DefaultTerminal, Frame, crossterm::event::{
        Event,
        KeyCode,
        KeyEvent,
        KeyEventKind
    }, style::Stylize, symbols::border, text::{
        Line, Text
    }, widgets::{
        Block, Paragraph, Widget,
    }
};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use crate::{coordinator::data::{LogEntity, LogEntityData, Message, TUIMessage}, natpmpc::ds::NATPMPResult};

const G_EVENT_LOG_SIZE: usize = 200;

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
    tui_state: AppData,
}
impl App {
    pub async fn run(
        &mut self,
        terminal: &mut DefaultTerminal,
        tx_coord: UnboundedSender<Message>, 
        mut rx_app: UnboundedReceiver<Message>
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
                Some(msg) = rx_app.recv() => {
                    match msg {
                        Message::TUI(tui_message) => self.handle_msg(tui_message),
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

    fn handle_msg(&mut self, msg: TUIMessage) {
        match msg {
            TUIMessage::LogAppend(log_entity) => {
                match log_entity.data {
                    LogEntityData::Failure(_) => {
                        self.tui_state.total_failure_count += 1;
                    },
                    LogEntityData::Success(_) => {},
                };

                self.tui_state.event_log.push_back(log_entity);
                if self.tui_state.event_log.len() >= G_EVENT_LOG_SIZE {
                    self.tui_state.event_log.pop_front();
                }
            },
            TUIMessage::CurrentPort(value) => {
                self.tui_state.current_port = nat_res_to_string(value); 
            },
            TUIMessage::CurrentPublicIP(value) => {
                self.tui_state.current_pub_ip = nat_res_to_string(value); 
            },
            TUIMessage::CurrentGateway(value) => {
                self.tui_state.current_gw = nat_res_to_string(value); 
            },
            TUIMessage::CurrentEpoch(value) => {
                self.tui_state.current_epoch = nat_res_to_string(value); 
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

            let lines = self.tui_state.event_log.iter().map(|l| Line::from(l)).collect::<Vec<Line>>();
            let text = Text::from(lines);

            Paragraph::new(text)
                // .centered()
                .block(block)
                .render(area, buf);
    }
}

impl From<&LogEntity> for Line<'static> {
    fn from(value: &LogEntity) -> Self {
        match &value.data {
            LogEntityData::Success(natpmpresult) => {
                let port = match natpmpresult.port {
                    Some(p) => p.to_string(),
                    None => "(no port)".to_string(),
                };

                let ip = match natpmpresult.public_ip {
                    Some(ref i) => i.to_string(),
                    None => "(no ip)".to_string(),
                };

                Line::from(vec![
                    value.time.format("%Y-%m-%d %H:%M:%S ").to_string().into(),
                    "OK ".into(),
                    ip.into(),
                    ":".into(),
                    port.into(),
                ])
            },
            LogEntityData::Failure(natpmperror) => {
                Line::from(vec![
                    value.time.format("%Y-%m-%d %H:%M:%S ").to_string().into(),
                    "FAIL".into(),
                ])
            },
        }
    }
}
fn nat_res_to_string<T: std::fmt::Display>(opt: Option<T>) -> String {
    match opt {
        Some(val) => val.to_string(),
        None => "None".to_string(),
    }
}
