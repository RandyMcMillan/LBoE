#[cfg(feature = "terminal")]
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
#[cfg(feature = "terminal")]
use ratatui::backend::CrosstermBackend;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Margin},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{
        Block, BorderType, Borders, List, ListItem, ListState, Paragraph, Scrollbar,
        ScrollbarOrientation, ScrollbarState, Wrap,
    },
    Frame, Terminal,
};
use std::io;

// ── Key input (platform-neutral; converted from crossterm or ratzilla) ────────

pub enum Key {
    Char(char),
    Enter,
    Esc,
    Up,
    Down,
    Left,
    Right,
    PageUp,
    PageDown,
    Backspace,
    Other,
}

/// What a handled key wants the loop to do next.
pub enum KeyResult {
    Continue,
    Quit,
    /// Enter pressed in the agent panel (native builds ask; web ignores).
    AskAgent,
}

// ── Embedded text files ────────────────────────────────────────────────────────

static INTRO: &[&[u8]] = &[
    include_bytes!("../intro_p0.txt"),
    include_bytes!("../intro_p1.txt"),
    include_bytes!("../intro_p2.txt"),
    include_bytes!("../intro_p3.txt"),
    include_bytes!("../intro_p4.txt"),
    include_bytes!("../intro_p5.txt"),
    include_bytes!("../intro_p6.txt"),
    include_bytes!("../intro_p7.txt"),
    include_bytes!("../intro_p8.txt"),
    include_bytes!("../intro_p9.txt"),
];

static TABLET1: &[&[u8]] = &[
    include_bytes!("../tablet1_p10.txt"),
    include_bytes!("../tablet1_p11.txt"),
    include_bytes!("../tablet1_p12.txt"),
    include_bytes!("../tablet1_p13.txt"),
    include_bytes!("../tablet1_p14.txt"),
    include_bytes!("../tablet1_p15.txt"),
    include_bytes!("../tablet1_p16.txt"),
    include_bytes!("../tablet1_p17.txt"),
    include_bytes!("../tablet1_p18.txt"),
    include_bytes!("../tablet1_p19.txt"),
    include_bytes!("../tablet1_p20.txt"),
    include_bytes!("../tablet1_p21.txt"),
    include_bytes!("../tablet1_p22.txt"),
    include_bytes!("../tablet1_p23.txt"),
    include_bytes!("../tablet1_p24.txt"),
    include_bytes!("../tablet1_p25.txt"),
    include_bytes!("../tablet1_p26.txt"),
];

static TABLET2: &[&[u8]] = &[
    include_bytes!("../tablet2_p27.txt"),
    include_bytes!("../tablet2_p28.txt"),
    include_bytes!("../tablet2_p29.txt"),
    include_bytes!("../tablet2_p30.txt"),
    include_bytes!("../tablet2_p31.txt"),
    include_bytes!("../tablet2_p32.txt"),
    include_bytes!("../tablet2_p33.txt"),
    include_bytes!("../tablet2_p34.txt"),
    include_bytes!("../tablet2_p35.txt"),
    include_bytes!("../tablet2_p36.txt"),
    include_bytes!("../tablet2_p37.txt"),
    include_bytes!("../tablet2_p38.txt"),
    include_bytes!("../tablet2_p39.txt"),
    include_bytes!("../tablet2_p40.txt"),
    include_bytes!("../tablet2_p41.txt"),
    include_bytes!("../tablet2_p42.txt"),
    include_bytes!("../tablet2_p43.txt"),
];

static TABLET3: &[&[u8]] = &[
    include_bytes!("../tablet3_p44.txt"),
    include_bytes!("../tablet3_p45.txt"),
    include_bytes!("../tablet3_p46.txt"),
    include_bytes!("../tablet3_p47.txt"),
    include_bytes!("../tablet3_p48.txt"),
    include_bytes!("../tablet3_p49.txt"),
    include_bytes!("../tablet3_p50.txt"),
    include_bytes!("../tablet3_p51.txt"),
    include_bytes!("../tablet3_p52.txt"),
    include_bytes!("../tablet3_p53.txt"),
    include_bytes!("../tablet3_p54.txt"),
    include_bytes!("../tablet3_p55.txt"),
    include_bytes!("../tablet3_p56.txt"),
    include_bytes!("../tablet3_p57.txt"),
    include_bytes!("../tablet3_p58.txt"),
    include_bytes!("../tablet3_p59.txt"),
    include_bytes!("../tablet3_p60.txt"),
];

static TABLET4: &[&[u8]] = &[
    include_bytes!("../tablet4_p61.txt"),
    include_bytes!("../tablet4_p62.txt"),
    include_bytes!("../tablet4_p63.txt"),
    include_bytes!("../tablet4_p64.txt"),
    include_bytes!("../tablet4_p65.txt"),
    include_bytes!("../tablet4_p66.txt"),
    include_bytes!("../tablet4_p67.txt"),
    include_bytes!("../tablet4_p68.txt"),
    include_bytes!("../tablet4_p69.txt"),
    include_bytes!("../tablet4_p70.txt"),
    include_bytes!("../tablet4_p71.txt"),
    include_bytes!("../tablet4_p72.txt"),
    include_bytes!("../tablet4_p73.txt"),
    include_bytes!("../tablet4_p74.txt"),
    include_bytes!("../tablet4_p75.txt"),
    include_bytes!("../tablet4_p76.txt"),
    include_bytes!("../tablet4_p77.txt"),
];

static TABLET5: &[&[u8]] = &[
    include_bytes!("../tablet5_p78.txt"),
    include_bytes!("../tablet5_p79.txt"),
    include_bytes!("../tablet5_p80.txt"),
    include_bytes!("../tablet5_p81.txt"),
    include_bytes!("../tablet5_p82.txt"),
    include_bytes!("../tablet5_p83.txt"),
    include_bytes!("../tablet5_p84.txt"),
    include_bytes!("../tablet5_p85.txt"),
    include_bytes!("../tablet5_p86.txt"),
    include_bytes!("../tablet5_p87.txt"),
    include_bytes!("../tablet5_p88.txt"),
    include_bytes!("../tablet5_p89.txt"),
    include_bytes!("../tablet5_p90.txt"),
    include_bytes!("../tablet5_p91.txt"),
    include_bytes!("../tablet5_p92.txt"),
    include_bytes!("../tablet5_p93.txt"),
    include_bytes!("../tablet5_p94.txt"),
    include_bytes!("../tablet5_p95.txt"),
];

static TABLET6: &[&[u8]] = &[
    include_bytes!("../tablet6_p96.txt"),
    include_bytes!("../tablet6_p97.txt"),
    include_bytes!("../tablet6_p98.txt"),
    include_bytes!("../tablet6_p99.txt"),
    include_bytes!("../tablet6_p100.txt"),
    include_bytes!("../tablet6_p101.txt"),
    include_bytes!("../tablet6_p102.txt"),
    include_bytes!("../tablet6_p103.txt"),
    include_bytes!("../tablet6_p104.txt"),
    include_bytes!("../tablet6_p105.txt"),
    include_bytes!("../tablet6_p106.txt"),
    include_bytes!("../tablet6_p107.txt"),
    include_bytes!("../tablet6_p108.txt"),
    include_bytes!("../tablet6_p109.txt"),
    include_bytes!("../tablet6_p110.txt"),
    include_bytes!("../tablet6_p111.txt"),
    include_bytes!("../tablet6_p112.txt"),
];

static TABLET7: &[&[u8]] = &[
    include_bytes!("../tablet7_p113.txt"),
    include_bytes!("../tablet7_p114.txt"),
    include_bytes!("../tablet7_p115.txt"),
    include_bytes!("../tablet7_p116.txt"),
    include_bytes!("../tablet7_p117.txt"),
    include_bytes!("../tablet7_p118.txt"),
    include_bytes!("../tablet7_p119.txt"),
    include_bytes!("../tablet7_p120.txt"),
    include_bytes!("../tablet7_p121.txt"),
    include_bytes!("../tablet7_p122.txt"),
    include_bytes!("../tablet7_p123.txt"),
    include_bytes!("../tablet7_p124.txt"),
    include_bytes!("../tablet7_p125.txt"),
    include_bytes!("../tablet7_p126.txt"),
    include_bytes!("../tablet7_p127.txt"),
    include_bytes!("../tablet7_p128.txt"),
    include_bytes!("../tablet7_p129.txt"),
    include_bytes!("../tablet7_p130.txt"),
];

static TABLET8: &[&[u8]] = &[
    include_bytes!("../tablet8_p131.txt"),
    include_bytes!("../tablet8_p132.txt"),
    include_bytes!("../tablet8_p133.txt"),
    include_bytes!("../tablet8_p134.txt"),
    include_bytes!("../tablet8_p135.txt"),
    include_bytes!("../tablet8_p136.txt"),
    include_bytes!("../tablet8_p137.txt"),
    include_bytes!("../tablet8_p138.txt"),
    include_bytes!("../tablet8_p139.txt"),
    include_bytes!("../tablet8_p140.txt"),
    include_bytes!("../tablet8_p141.txt"),
    include_bytes!("../tablet8_p142.txt"),
    include_bytes!("../tablet8_p143.txt"),
    include_bytes!("../tablet8_p144.txt"),
    include_bytes!("../tablet8_p145.txt"),
    include_bytes!("../tablet8_p146.txt"),
    include_bytes!("../tablet8_p147.txt"),
];

static TABLET9: &[&[u8]] = &[
    include_bytes!("../tablet9_p148.txt"),
    include_bytes!("../tablet9_p149.txt"),
    include_bytes!("../tablet9_p150.txt"),
    include_bytes!("../tablet9_p151.txt"),
    include_bytes!("../tablet9_p152.txt"),
    include_bytes!("../tablet9_p153.txt"),
    include_bytes!("../tablet9_p154.txt"),
    include_bytes!("../tablet9_p155.txt"),
    include_bytes!("../tablet9_p156.txt"),
    include_bytes!("../tablet9_p157.txt"),
    include_bytes!("../tablet9_p158.txt"),
    include_bytes!("../tablet9_p159.txt"),
    include_bytes!("../tablet9_p160.txt"),
    include_bytes!("../tablet9_p161.txt"),
    include_bytes!("../tablet9_p162.txt"),
    include_bytes!("../tablet9_p163.txt"),
    include_bytes!("../tablet9_p164.txt"),
];

static TABLET10: &[&[u8]] = &[
    include_bytes!("../tablet10_p165.txt"),
    include_bytes!("../tablet10_p166.txt"),
    include_bytes!("../tablet10_p167.txt"),
    include_bytes!("../tablet10_p168.txt"),
    include_bytes!("../tablet10_p169.txt"),
    include_bytes!("../tablet10_p170.txt"),
    include_bytes!("../tablet10_p171.txt"),
    include_bytes!("../tablet10_p172.txt"),
    include_bytes!("../tablet10_p173.txt"),
    include_bytes!("../tablet10_p174.txt"),
    include_bytes!("../tablet10_p175.txt"),
    include_bytes!("../tablet10_p176.txt"),
    include_bytes!("../tablet10_p177.txt"),
    include_bytes!("../tablet10_p178.txt"),
    include_bytes!("../tablet10_p179.txt"),
    include_bytes!("../tablet10_p180.txt"),
    include_bytes!("../tablet10_p181.txt"),
    include_bytes!("../tablet10_p182.txt"),
];

static TABLET11: &[&[u8]] = &[
    include_bytes!("../tablet11_p183.txt"),
    include_bytes!("../tablet11_p184.txt"),
    include_bytes!("../tablet11_p185.txt"),
    include_bytes!("../tablet11_p186.txt"),
    include_bytes!("../tablet11_p187.txt"),
    include_bytes!("../tablet11_p188.txt"),
    include_bytes!("../tablet11_p189.txt"),
    include_bytes!("../tablet11_p190.txt"),
    include_bytes!("../tablet11_p191.txt"),
    include_bytes!("../tablet11_p192.txt"),
    include_bytes!("../tablet11_p193.txt"),
    include_bytes!("../tablet11_p194.txt"),
    include_bytes!("../tablet11_p195.txt"),
    include_bytes!("../tablet11_p196.txt"),
    include_bytes!("../tablet11_p197.txt"),
    include_bytes!("../tablet11_p198.txt"),
    include_bytes!("../tablet11_p199.txt"),
    include_bytes!("../tablet11_p200.txt"),
];

static TABLET12: &[&[u8]] = &[
    include_bytes!("../tablet12_p201.txt"),
    include_bytes!("../tablet12_p202.txt"),
    include_bytes!("../tablet12_p203.txt"),
    include_bytes!("../tablet12_p204.txt"),
    include_bytes!("../tablet12_p205.txt"),
    include_bytes!("../tablet12_p206.txt"),
    include_bytes!("../tablet12_p207.txt"),
    include_bytes!("../tablet12_p208.txt"),
    include_bytes!("../tablet12_p209.txt"),
    include_bytes!("../tablet12_p210.txt"),
    include_bytes!("../tablet12_p211.txt"),
    include_bytes!("../tablet12_p212.txt"),
    include_bytes!("../tablet12_p213.txt"),
    include_bytes!("../tablet12_p214.txt"),
    include_bytes!("../tablet12_p215.txt"),
    include_bytes!("../tablet12_p216.txt"),
    include_bytes!("../tablet12_p217.txt"),
];

static TABLET13: &[&[u8]] = &[
    include_bytes!("../tablet13_p218.txt"),
    include_bytes!("../tablet13_p219.txt"),
    include_bytes!("../tablet13_p220.txt"),
    include_bytes!("../tablet13_p221.txt"),
    include_bytes!("../tablet13_p222.txt"),
    include_bytes!("../tablet13_p223.txt"),
    include_bytes!("../tablet13_p224.txt"),
    include_bytes!("../tablet13_p225.txt"),
    include_bytes!("../tablet13_p226.txt"),
    include_bytes!("../tablet13_p227.txt"),
    include_bytes!("../tablet13_p228.txt"),
    include_bytes!("../tablet13_p229.txt"),
    include_bytes!("../tablet13_p230.txt"),
    include_bytes!("../tablet13_p231.txt"),
    include_bytes!("../tablet13_p232.txt"),
    include_bytes!("../tablet13_p233.txt"),
];

static TABLET14: &[&[u8]] = &[
    include_bytes!("../tablet14_p234.txt"),
    include_bytes!("../tablet14_p235.txt"),
    include_bytes!("../tablet14_p236.txt"),
    include_bytes!("../tablet14_p237.txt"),
];

static GLOSSARY: &[&[u8]] = &[
    include_bytes!("../glossary_p238.txt"),
    include_bytes!("../glossary_p239.txt"),
    include_bytes!("../glossary_p240.txt"),
    include_bytes!("../glossary_p241.txt"),
    include_bytes!("../glossary_p242.txt"),
    include_bytes!("../glossary_p243.txt"),
    include_bytes!("../glossary_p244.txt"),
    include_bytes!("../glossary_p245.txt"),
    include_bytes!("../glossary_p246.txt"),
];

// ── Chapter catalogue ──────────────────────────────────────────────────────────

pub struct Chapter {
    pub title: &'static str,
    pub pages: &'static [&'static [u8]],
}

pub static CHAPTERS: &[Chapter] = &[
    Chapter {
        title: "Introduction",
        pages: INTRO,
    },
    Chapter {
        title: "Tablet  I",
        pages: TABLET1,
    },
    Chapter {
        title: "Tablet  II",
        pages: TABLET2,
    },
    Chapter {
        title: "Tablet  III",
        pages: TABLET3,
    },
    Chapter {
        title: "Tablet  IV",
        pages: TABLET4,
    },
    Chapter {
        title: "Tablet  V",
        pages: TABLET5,
    },
    Chapter {
        title: "Tablet  VI",
        pages: TABLET6,
    },
    Chapter {
        title: "Tablet  VII",
        pages: TABLET7,
    },
    Chapter {
        title: "Tablet  VIII",
        pages: TABLET8,
    },
    Chapter {
        title: "Tablet  IX",
        pages: TABLET9,
    },
    Chapter {
        title: "Tablet  X",
        pages: TABLET10,
    },
    Chapter {
        title: "Tablet  XI",
        pages: TABLET11,
    },
    Chapter {
        title: "Tablet  XII",
        pages: TABLET12,
    },
    Chapter {
        title: "Tablet  XIII",
        pages: TABLET13,
    },
    Chapter {
        title: "Tablet  XIV",
        pages: TABLET14,
    },
    Chapter {
        title: "Glossary",
        pages: GLOSSARY,
    },
];

// ── App state ──────────────────────────────────────────────────────────────────

#[derive(PartialEq)]
pub enum View {
    Toc,
    Reading,
}

pub struct App {
    pub view: View,
    pub toc_state: ListState,
    pub chapter_idx: usize,
    pub page_idx: usize,
    pub scroll: usize,
    pub wrapped_lines: Vec<String>,
    pub scrollbar_state: ScrollbarState,
    pub agent_active: bool,
    pub agent_input: String,
    pub agent_transcript: Vec<(String, String)>,
    pub agent_status: String,
}

impl App {
    pub fn new() -> Self {
        let mut toc_state = ListState::default();
        toc_state.select(Some(0));
        App {
            view: View::Toc,
            toc_state,
            chapter_idx: 0,
            page_idx: 0,
            scroll: 0,
            wrapped_lines: Vec::new(),
            scrollbar_state: ScrollbarState::default(),
            agent_active: false,
            agent_input: String::new(),
            agent_transcript: Vec::new(),
            agent_status: String::new(),
        }
    }

    /// Ask the Enki agent about the current page. Blocking HTTP call — the
    /// event loop paints `agent_status` before invoking this.
    #[cfg(feature = "terminal")]
    pub fn ask_enki(&mut self) {
        let question = self.agent_input.trim().to_string();
        if question.is_empty() {
            return;
        }
        self.agent_input.clear();

        let raw = CHAPTERS[self.chapter_idx].pages[self.page_idx];
        let (page_text, global) = corpus::normalize_page(raw);
        let slug = corpus::section_slug(self.chapter_idx);
        let page_id = format!("{slug}_p{}", global.unwrap_or(0));

        let prompt = agent::enki_prompt(&page_id, &page_text, &question);
        let addr =
            std::env::var("LBOE_AGENT_ADDR").unwrap_or_else(|_| "127.0.0.1:9000".to_string());
        let api_key = std::env::var("LBOE_AGENT_API_KEY").ok();

        match agent::post_infer(&addr, api_key.as_deref(), &prompt, 400, 0.7) {
            Ok(answer) => self.agent_transcript.push((question, answer)),
            Err(e) => self.agent_transcript.push((
                question,
                format!("(enki is silent — is enki-serve running? {e})"),
            )),
        }
    }

    pub fn open_chapter(&mut self, chapter_idx: usize, content_width: u16) {
        self.chapter_idx = chapter_idx;
        self.page_idx = 0;
        self.scroll = 0;
        self.view = View::Reading;
        self.rebuild_cache(content_width);
    }

    pub fn rebuild_cache(&mut self, width: u16) {
        let raw = CHAPTERS[self.chapter_idx].pages[self.page_idx];
        let text = String::from_utf8_lossy(raw);
        self.wrapped_lines = wrap_text(&text, width as usize);
        let total = self.wrapped_lines.len().saturating_sub(1);
        self.scrollbar_state = ScrollbarState::new(total).position(self.scroll);
    }

    pub fn scroll_down(&mut self, content_height: usize) {
        let max = self.wrapped_lines.len().saturating_sub(content_height);
        if self.scroll < max {
            self.scroll += 1;
            self.scrollbar_state = self.scrollbar_state.position(self.scroll);
        }
    }

    pub fn scroll_up(&mut self) {
        if self.scroll > 0 {
            self.scroll -= 1;
            self.scrollbar_state = self.scrollbar_state.position(self.scroll);
        }
    }

    pub fn next_page(&mut self, content_width: u16) {
        let total_pages = CHAPTERS[self.chapter_idx].pages.len();
        if self.page_idx + 1 < total_pages {
            self.page_idx += 1;
            self.scroll = 0;
            self.rebuild_cache(content_width);
        }
    }

    pub fn prev_page(&mut self, content_width: u16) {
        if self.page_idx > 0 {
            self.page_idx -= 1;
            self.scroll = 0;
            self.rebuild_cache(content_width);
        }
    }

    pub fn toc_next(&mut self) {
        let i = self.toc_state.selected().unwrap_or(0);
        self.toc_state.select(Some((i + 1).min(CHAPTERS.len() - 1)));
    }

    pub fn toc_prev(&mut self) {
        let i = self.toc_state.selected().unwrap_or(0);
        self.toc_state.select(Some(i.saturating_sub(1)));
    }

    /// Handle one key press for the current view. Platform loops convert their
    /// native key codes to `Key` and call this.
    pub fn handle_key(&mut self, key: Key, content_height: usize, content_width: u16) -> KeyResult {
        match self.view {
            View::Toc => match key {
                Key::Char('q') | Key::Char('Q') => return KeyResult::Quit,
                Key::Down | Key::Char('j') => self.toc_next(),
                Key::Up | Key::Char('k') => self.toc_prev(),
                Key::Enter | Key::Char('l') => {
                    if let Some(idx) = self.toc_state.selected() {
                        self.open_chapter(idx, content_width);
                    }
                }
                _ => {}
            },
            View::Reading => {
                if self.agent_active {
                    match key {
                        Key::Esc => self.agent_active = false,
                        Key::Enter => return KeyResult::AskAgent,
                        Key::Char(c) => self.agent_input.push(c),
                        Key::Backspace => {
                            self.agent_input.pop();
                        }
                        _ => {}
                    }
                } else {
                    match key {
                        Key::Char('q') | Key::Char('Q') => return KeyResult::Quit,
                        Key::Esc | Key::Char('h') => self.view = View::Toc,
                        Key::Char('a') | Key::Char('A') => {
                            #[cfg(feature = "terminal")]
                            {
                                self.agent_active = true;
                            }
                        }
                        Key::Down | Key::Char('j') => self.scroll_down(content_height),
                        Key::Up | Key::Char('k') => self.scroll_up(),
                        Key::Right | Key::Char('n') | Key::PageDown => {
                            self.next_page(content_width);
                        }
                        Key::Left | Key::Char('p') | Key::PageUp => {
                            self.prev_page(content_width);
                        }
                        _ => {}
                    }
                }
            }
        }
        KeyResult::Continue
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

// ── Text wrapping ──────────────────────────────────────────────────────────────

pub fn wrap_text(text: &str, width: usize) -> Vec<String> {
    if width == 0 {
        return vec![];
    }
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let para = paragraph.replace('\r', "").replace('\u{FFFC}', "");
        if para.trim().is_empty() {
            lines.push(String::new());
            continue;
        }
        let mut current = String::new();
        let mut col = 0usize;
        for word in para.split_whitespace() {
            let wlen = word.chars().count();
            if col == 0 {
                current.push_str(word);
                col = wlen;
            } else if col + 1 + wlen <= width {
                current.push(' ');
                current.push_str(word);
                col += 1 + wlen;
            } else {
                lines.push(std::mem::take(&mut current));
                current.push_str(word);
                col = wlen;
            }
        }
        if !current.is_empty() {
            lines.push(current);
        }
    }
    lines
}

// ── Rendering ─────────────────────────────────────────────────────────────────

const AMBER: Color = Color::Rgb(255, 176, 0);
const GOLD: Color = Color::Rgb(212, 175, 55);
const STONE: Color = Color::Rgb(200, 185, 150);
const DIM: Color = Color::Rgb(120, 110, 80);
const BG: Color = Color::Rgb(18, 14, 8);

pub fn render_toc(f: &mut Frame, app: &mut App) {
    let area = f.area();

    let outer = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .border_style(Style::default().fg(GOLD))
        .title(Line::from(vec![
            Span::styled(" \u{2726} ", Style::default().fg(AMBER)),
            Span::styled(
                "THE LOST BOOK OF ENKI",
                Style::default().fg(AMBER).add_modifier(Modifier::BOLD),
            ),
            Span::styled(" \u{2726} ", Style::default().fg(AMBER)),
        ]))
        .title_alignment(Alignment::Center)
        .style(Style::default().bg(BG));

    let inner = outer.inner(area);
    f.render_widget(outer, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(1),
            Constraint::Length(2),
        ])
        .split(inner);

    let subtitle = Paragraph::new(Line::from(vec![Span::styled(
        "Memoirs and Prophecies of an Extraterrestrial God",
        Style::default().fg(STONE).add_modifier(Modifier::ITALIC),
    )]))
    .alignment(Alignment::Center);
    f.render_widget(subtitle, chunks[0]);

    let items: Vec<ListItem> = CHAPTERS
        .iter()
        .enumerate()
        .map(|(i, ch)| {
            let pages = ch.pages.len();
            let line = Line::from(vec![
                Span::styled(format!(" {:>2}. ", i + 1), Style::default().fg(DIM)),
                Span::styled(
                    ch.title,
                    Style::default().fg(STONE).add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!("  ({} page{})", pages, if pages == 1 { "" } else { "s" }),
                    Style::default().fg(DIM),
                ),
            ]);
            ListItem::new(line)
        })
        .collect();

    let list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(DIM))
                .title(Span::styled(
                    " Table of Contents ",
                    Style::default().fg(GOLD),
                )),
        )
        .highlight_style(
            Style::default()
                .fg(AMBER)
                .bg(Color::Rgb(40, 30, 10))
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("\u{25b6} ");

    f.render_stateful_widget(list, chunks[1], &mut app.toc_state);

    let footer = Paragraph::new(Line::from(vec![
        Span::styled(" \u{2191}\u{2193} ", Style::default().fg(AMBER)),
        Span::styled("Navigate  ", Style::default().fg(DIM)),
        Span::styled(" Enter ", Style::default().fg(AMBER)),
        Span::styled("Open  ", Style::default().fg(DIM)),
        Span::styled(" q ", Style::default().fg(AMBER)),
        Span::styled("Quit", Style::default().fg(DIM)),
    ]))
    .alignment(Alignment::Center);
    f.render_widget(footer, chunks[2]);
}

pub fn render_reading(f: &mut Frame, app: &mut App) {
    let area = f.area();
    let ch = &CHAPTERS[app.chapter_idx];
    let total_pages = ch.pages.len();

    let title_text = format!(
        " {} \u{2014} page {}/{} ",
        ch.title,
        app.page_idx + 1,
        total_pages
    );
    let outer = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .border_style(Style::default().fg(GOLD))
        .title(Line::from(vec![
            Span::styled(" \u{2726} ", Style::default().fg(AMBER)),
            Span::styled(
                title_text,
                Style::default().fg(AMBER).add_modifier(Modifier::BOLD),
            ),
            Span::styled("\u{2726} ", Style::default().fg(AMBER)),
        ]))
        .title_alignment(Alignment::Center)
        .style(Style::default().bg(BG));

    let inner = outer.inner(area);
    f.render_widget(outer, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(2)])
        .split(inner);

    let content_area = chunks[0];
    let content_height = content_area.height as usize;
    let content_width = content_area.width.saturating_sub(2);

    if app.wrapped_lines.is_empty() {
        app.rebuild_cache(content_width);
    }

    if app.agent_active {
        let agent_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(3), Constraint::Length(3)])
            .split(content_area);

        let mut lines: Vec<Line> = Vec::new();
        for (q, a) in &app.agent_transcript {
            lines.push(Line::from(Span::styled(
                format!(" You: {q}"),
                Style::default().fg(AMBER).add_modifier(Modifier::BOLD),
            )));
            for l in wrap_text(a, content_width as usize) {
                lines.push(Line::from(Span::styled(l, Style::default().fg(STONE))));
            }
            lines.push(Line::default());
        }
        if !app.agent_status.is_empty() {
            lines.push(Line::from(Span::styled(
                format!(" {}", app.agent_status),
                Style::default().fg(AMBER),
            )));
        }
        let start = lines.len().saturating_sub(agent_chunks[0].height as usize);
        let visible: Vec<Line> = lines.into_iter().skip(start).collect();

        let chat = Paragraph::new(visible)
            .block(
                Block::default()
                    .borders(Borders::LEFT | Borders::RIGHT)
                    .border_style(Style::default().fg(DIM)),
            )
            .wrap(Wrap { trim: false });
        f.render_widget(chat, agent_chunks[0]);

        let input = Paragraph::new(Line::from(vec![
            Span::styled(" > ", Style::default().fg(AMBER)),
            Span::styled(app.agent_input.clone(), Style::default().fg(STONE)),
            Span::styled("\u{2588}", Style::default().fg(DIM)),
        ]))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(DIM)),
        );
        f.render_widget(input, agent_chunks[1]);
    } else {
        let visible: Vec<Line> = app
            .wrapped_lines
            .iter()
            .skip(app.scroll)
            .take(content_height)
            .map(|l| {
                if l.is_empty() {
                    Line::default()
                } else {
                    Line::from(Span::styled(l.clone(), Style::default().fg(STONE)))
                }
            })
            .collect();

        let para = Paragraph::new(visible)
            .block(
                Block::default()
                    .borders(Borders::LEFT | Borders::RIGHT)
                    .border_style(Style::default().fg(DIM)),
            )
            .wrap(Wrap { trim: false });

        f.render_widget(para, content_area);

        let total_lines = app.wrapped_lines.len();
        let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
            .begin_symbol(Some("\u{2191}"))
            .end_symbol(Some("\u{2193}"))
            .track_symbol(Some("\u{2502}"))
            .thumb_symbol("\u{2588}");

        app.scrollbar_state =
            ScrollbarState::new(total_lines.saturating_sub(content_height)).position(app.scroll);

        f.render_stateful_widget(
            scrollbar,
            content_area.inner(Margin {
                vertical: 1,
                horizontal: 0,
            }),
            &mut app.scrollbar_state,
        );
    }

    let mut footer_spans = vec![
        Span::styled(" \u{2191}\u{2193} ", Style::default().fg(AMBER)),
        Span::styled("Scroll  ", Style::default().fg(DIM)),
        Span::styled(" \u{2190}\u{2192} ", Style::default().fg(AMBER)),
        Span::styled("Prev/Next Page  ", Style::default().fg(DIM)),
    ];
    if app.agent_active {
        footer_spans.push(Span::styled(" Enter ", Style::default().fg(AMBER)));
        footer_spans.push(Span::styled("Ask  ", Style::default().fg(DIM)));
    } else {
        footer_spans.push(Span::styled(" a ", Style::default().fg(AMBER)));
        footer_spans.push(Span::styled("Ask Enki  ", Style::default().fg(DIM)));
    }
    footer_spans.push(Span::styled(" Esc ", Style::default().fg(AMBER)));
    footer_spans.push(Span::styled("Contents  ", Style::default().fg(DIM)));
    footer_spans.push(Span::styled(" q ", Style::default().fg(AMBER)));
    footer_spans.push(Span::styled("Quit", Style::default().fg(DIM)));

    let footer = Paragraph::new(Line::from(footer_spans)).alignment(Alignment::Center);
    f.render_widget(footer, chunks[1]);
}

// ── Entry point ───────────────────────────────────────────────────────────────

#[cfg(all(feature = "terminal", not(target_arch = "wasm32")))]
pub fn run_app() -> Result<(), io::Error> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let result = event_loop(&mut terminal);

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    result
}

#[cfg(all(feature = "terminal", not(target_arch = "wasm32")))]
fn event_loop(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> Result<(), io::Error> {
    let mut app = App::new();
    let mut last_width: u16 = 0;

    loop {
        terminal.draw(|f| match app.view {
            View::Toc => render_toc(f, &mut app),
            View::Reading => render_reading(f, &mut app),
        })?;

        let current_width = terminal.size()?.width;
        if app.view == View::Reading && current_width != last_width {
            let w = current_width.saturating_sub(4);
            app.rebuild_cache(w);
            last_width = current_width;
        }

        if event::poll(std::time::Duration::from_millis(16))? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                let key = match key.code {
                    KeyCode::Char(c) => Key::Char(c),
                    KeyCode::Enter => Key::Enter,
                    KeyCode::Esc => Key::Esc,
                    KeyCode::Up => Key::Up,
                    KeyCode::Down => Key::Down,
                    KeyCode::Left => Key::Left,
                    KeyCode::Right => Key::Right,
                    KeyCode::PageUp => Key::PageUp,
                    KeyCode::PageDown => Key::PageDown,
                    KeyCode::Backspace => Key::Backspace,
                    _ => Key::Other,
                };
                let size = terminal.size()?;
                let content_height = size.height.saturating_sub(6) as usize;
                let content_width = size.width.saturating_sub(4);
                match app.handle_key(key, content_height, content_width) {
                    KeyResult::Continue => {}
                    KeyResult::Quit => break,
                    KeyResult::AskAgent => {
                        app.agent_status = "Enki is thinking\u{2026}".to_string();
                        terminal.draw(|f| {
                            if app.view == View::Toc {
                                render_toc(f, &mut app);
                            } else {
                                render_reading(f, &mut app);
                            }
                        })?;
                        app.ask_enki();
                        app.agent_status.clear();
                    }
                }
                last_width = terminal.size()?.width;
            }
        }
    }

    Ok(())
}

/// Web build: the same reader on a ratzilla backend, driven by browser key
/// events. The agent panel is native-only in this version (no wasm client).
#[cfg(target_arch = "wasm32")]
mod wasm_critical_section {
    // ratatui-core requires a critical-section implementation on
    // wasm32-unknown-unknown; the browser is single-threaded here, so the
    // acquire/release pair is a no-op.
    struct WasmCriticalSection;

    unsafe impl critical_section::Impl for WasmCriticalSection {
        unsafe fn acquire() -> critical_section::RawRestoreState {}

        unsafe fn release(_: critical_section::RawRestoreState) {}
    }

    critical_section::set_impl!(WasmCriticalSection);
}

#[cfg(target_arch = "wasm32")]
pub fn run_app() -> Result<(), io::Error> {
    use ratzilla::event::KeyCode as WebKey;
    use ratzilla::{DomBackend, WebRenderer};
    use std::cell::RefCell;
    use std::rc::Rc;

    let app = Rc::new(RefCell::new(App::new()));
    let size_cell = Rc::new(std::cell::Cell::new((100u16, 30u16)));
    let last_width = Rc::new(std::cell::Cell::new(0u16));

    let backend = DomBackend::new_by_id("app").map_err(io::Error::other)?;
    let mut terminal = Terminal::new(backend).map_err(io::Error::other)?;

    terminal
        .on_key_event({
            let app = app.clone();
            let size_cell = size_cell.clone();
            move |key_event| {
                let key = match key_event.code {
                    WebKey::Char(c) => Key::Char(c),
                    WebKey::Enter => Key::Enter,
                    WebKey::Esc => Key::Esc,
                    WebKey::Up => Key::Up,
                    WebKey::Down => Key::Down,
                    WebKey::Left => Key::Left,
                    WebKey::Right => Key::Right,
                    WebKey::PageUp => Key::PageUp,
                    WebKey::PageDown => Key::PageDown,
                    WebKey::Backspace => Key::Backspace,
                    _ => Key::Other,
                };
                let (w, h) = size_cell.get();
                let content_width = w.saturating_sub(4);
                let content_height = h.saturating_sub(6) as usize;
                app.borrow_mut()
                    .handle_key(key, content_height, content_width);
            }
        })
        .map_err(io::Error::other)?;

    // Mouse: left-click a TOC row to open that chapter (row 4 is the first
    // item: 1 border row + 3 subtitle rows).
    use ratzilla::event::{MouseButton, MouseEventKind};
    terminal
        .on_mouse_event({
            let app = app.clone();
            let size_cell = size_cell.clone();
            move |event| {
                if event.kind != MouseEventKind::SingleClick(MouseButton::Left) {
                    return;
                }
                let mut app = app.borrow_mut();
                if app.view != View::Toc {
                    return;
                }
                let idx = event.row.saturating_sub(4) as usize;
                if idx < CHAPTERS.len() {
                    let (w, _) = size_cell.get();
                    app.toc_state.select(Some(idx));
                    app.open_chapter(idx, w.saturating_sub(4));
                }
            }
        })
        .map_err(io::Error::other)?;

    // Mouse wheel: ratzilla does not map wheel events, so attach a raw
    // listener that scrolls the reading view line by line.
    if let Some(el) = ratzilla::web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.get_element_by_id("app_ratzilla_grid"))
    {
        use wasm_bindgen::JsCast;
        let app = app.clone();
        let size_cell = size_cell.clone();
        let target: ratzilla::web_sys::EventTarget = el.into();
        let cb = wasm_bindgen::closure::Closure::<dyn FnMut(ratzilla::web_sys::WheelEvent)>::new(
            move |e: ratzilla::web_sys::WheelEvent| {
                e.prevent_default();
                let dy = e.delta_y();
                let mut app = app.borrow_mut();
                let (_, h) = size_cell.get();
                if app.view == View::Reading && !app.agent_active {
                    let content_height = h.saturating_sub(6) as usize;
                    if dy > 0.0 {
                        app.scroll_down(content_height);
                    } else if dy < 0.0 {
                        app.scroll_up();
                    }
                }
            },
        );
        let _ = target.add_event_listener_with_callback("wheel", cb.as_ref().unchecked_ref());
        cb.forget();
    }

    terminal.draw_web({
        let app = app.clone();
        let size_cell = size_cell.clone();
        let last_width = last_width.clone();
        move |f: &mut Frame| {
            let mut app = app.borrow_mut();
            let area = f.area();
            size_cell.set((area.width, area.height));
            let w = area.width.saturating_sub(4);
            if app.view == View::Reading && w != last_width.get() {
                app.rebuild_cache(w);
                last_width.set(w);
            }
            match app.view {
                View::Toc => render_toc(f, &mut app),
                View::Reading => render_reading(f, &mut app),
            }
        }
    });

    Ok(())
}

// ── Corpus builder ─────────────────────────────────────────────────────────────

pub mod corpus {
    //! Builds ML-consumable corpus files from the embedded page files — the same
    //! bytes the TUI displays, so the corpus can never drift from the reader.
    //! Run via `cargo run --example corpus -- <out_dir>`; writes
    //! `enki-corpus.jsonl` (one record per page) and `enki-book.txt` (full text).

    use std::fmt::Write as _;
    use std::fs;
    use std::path::Path;

    /// One corpus record per page file.
    pub struct Record {
        pub id: String,
        pub source: &'static str,
        pub section: &'static str,
        pub title: &'static str,
        pub global_page: usize,
        pub text: String,
    }

    /// Machine-friendly section slug for a chapter-catalogue index.
    pub fn section_slug(index: usize) -> &'static str {
        match index {
            0 => "intro",
            1..=14 => match index {
                1 => "tablet1",
                2 => "tablet2",
                3 => "tablet3",
                4 => "tablet4",
                5 => "tablet5",
                6 => "tablet6",
                7 => "tablet7",
                8 => "tablet8",
                9 => "tablet9",
                10 => "tablet10",
                11 => "tablet11",
                12 => "tablet12",
                13 => "tablet13",
                _ => "tablet14",
            },
            _ => "glossary",
        }
    }

    /// Normalize a raw page file the way the reader presents it: CR/CRLF → LF,
    /// U+FFFC stripped, and the trailing standalone page number captured as
    /// metadata (it is pagination, not content).
    pub fn normalize_page(raw: &[u8]) -> (String, Option<usize>) {
        let decoded = String::from_utf8_lossy(raw);
        let cleaned: String = decoded
            .chars()
            .filter(|&c| c != '\u{FFFC}')
            .map(|c| if c == '\r' { '\n' } else { c })
            .collect();
        let mut lines: Vec<&str> = cleaned.lines().collect();
        let mut page = None;
        while let Some(last) = lines.last() {
            let trimmed = last.trim();
            if trimmed.is_empty() {
                lines.pop();
                continue;
            }
            if trimmed.chars().all(|c| c.is_ascii_digit()) {
                page = trimmed.parse().ok();
                lines.pop();
            }
            break;
        }
        (lines.join("\n"), page)
    }

    /// Minimal JSON string escaping; keeps the crate free of serde for this tool.
    fn escape_json(s: &str) -> String {
        let mut out = String::with_capacity(s.len() + 8);
        for c in s.chars() {
            match c {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\t' => out.push_str("\\t"),
                c if (c as u32) < 0x20 => {
                    let _ = write!(out, "\\u{:04x}", c as u32);
                }
                c => out.push(c),
            }
        }
        out
    }

    /// Build the corpus from the embedded chapter catalogue, in story order.
    /// Pages whose normalized text is empty are skipped — the source set
    /// contains one such page (glossary_p246 is a zero-byte file).
    pub fn build() -> Vec<Record> {
        let mut records = Vec::new();
        let mut expected_page = 0usize;
        for (chapter_index, chapter) in crate::CHAPTERS.iter().enumerate() {
            let slug = section_slug(chapter_index);
            for raw in chapter.pages {
                let (text, parsed) = normalize_page(raw);
                let global_page = parsed.unwrap_or(expected_page);
                expected_page = global_page + 1;
                if text.is_empty() {
                    eprintln!("corpus: skipping empty page {slug}_p{global_page}");
                    continue;
                }
                records.push(Record {
                    id: format!("{slug}_p{global_page}"),
                    source: "book",
                    section: slug,
                    title: chapter.title,
                    global_page,
                    text,
                });
            }
        }
        records
    }

    pub fn write_jsonl(records: &[Record], path: &Path) -> std::io::Result<()> {
        let mut out = String::new();
        for r in records {
            let _ = writeln!(
                out,
                "{{\"id\":\"{}\",\"source\":\"{}\",\"section\":\"{}\",\"title\":\"{}\",\"global_page\":{},\"text\":\"{}\"}}",
                r.id,
                r.source,
                r.section,
                escape_json(r.title),
                r.global_page,
                escape_json(&r.text)
            );
        }
        fs::write(path, out)
    }

    pub fn write_full_text(records: &[Record], path: &Path) -> std::io::Result<()> {
        let mut out = String::new();
        for r in records {
            out.push_str(&r.text);
            out.push_str("\n\n");
        }
        fs::write(path, out)
    }

    /// Build the corpus and write both outputs under `out_dir`.
    pub fn run(out_dir: &Path) -> std::io::Result<()> {
        fs::create_dir_all(out_dir)?;
        let records = build();
        let first = records.first().map(|r| r.global_page).unwrap_or(0);
        let last = records.last().map(|r| r.global_page).unwrap_or(0);
        let jsonl_path = out_dir.join("enki-corpus.jsonl");
        let txt_path = out_dir.join("enki-book.txt");
        write_jsonl(&records, &jsonl_path)?;
        write_full_text(&records, &txt_path)?;
        println!(
            "wrote {} records (pages {}-{}) to {}",
            records.len(),
            first,
            last,
            out_dir.display()
        );
        println!("  {}", jsonl_path.display());
        println!("  {}", txt_path.display());
        Ok(())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn normalize_page_strips_cr_fffc_and_trailing_number() {
            let mut raw = b"First line\rSecond line".to_vec();
            raw.extend_from_slice("\u{FFFC}".as_bytes());
            raw.extend_from_slice(b"\r106\r\n");
            let (text, page) = normalize_page(&raw);
            assert_eq!(text, "First line\nSecond line");
            assert_eq!(page, Some(106));
        }

        #[test]
        fn normalize_page_without_number_keeps_text() {
            let raw = b"Only text, no page number\n";
            let (text, page) = normalize_page(raw);
            assert_eq!(text, "Only text, no page number");
            assert_eq!(page, None);
        }

        #[test]
        fn escape_json_handles_quotes_controls_and_unicode() {
            let escaped = escape_json("say \"hi\"\n\t\u{1}\u{FFFC} end");
            assert_eq!(escaped, "say \\\"hi\\\"\\n\\t\\u0001\u{FFFC} end");
        }

        #[test]
        fn build_covers_all_pages_sequentially() {
            let records = build();
            // 247 page files minus the zero-byte glossary_p246.
            assert_eq!(records.len(), 246);
            assert_eq!(records[0].id, "intro_p0");
            assert_eq!(records[0].global_page, 0);
            assert_eq!(records.last().unwrap().section, "glossary");
            assert_eq!(records.last().unwrap().global_page, 245);
            for (i, r) in records.iter().enumerate() {
                assert_eq!(r.global_page, i, "page sequence breaks at record {i}");
                assert!(!r.text.is_empty(), "empty text at {}", r.id);
                assert!(r.text.chars().all(|c| c != '\r' && c != '\u{FFFC}'));
                let last_line = r.text.lines().last().unwrap_or("").trim();
                assert!(
                    !last_line.chars().all(|c| c.is_ascii_digit()) || last_line.is_empty(),
                    "trailing page number left in text at {}",
                    r.id
                );
            }
        }
    }
}

// ── Agent module ───────────────────────────────────────────────────────────────

#[cfg(feature = "terminal")]
pub mod agent;

// ── Installer ──────────────────────────────────────────────────────────────────

#[cfg(feature = "terminal")]
pub mod install;
