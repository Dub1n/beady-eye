//! The settings drawer's selection, editing and save/discard gestures.

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Rect;
use ratatui::style::Modifier;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Wrap};
use ratatui::Frame;

use crate::config::viewer_settings::{Draft, ObserverToggle};
use crate::view::fitted::cover;
use crate::view::palette;
use crate::view::query::{Edited, Query};
use crate::view::show::{show_window, window_block};
use crate::view::{Notch, Typing};

use super::drive::{Event, SettingsEvent, Showing};
use super::keys::{opens_settings, typing};
use super::reload::Reload;

pub(super) enum Settings {
    Global(Editor),
    Observer {
        toggle: Option<ObserverToggle>,
        message: String,
    },
}

pub(super) struct Editor {
    draft: Option<Draft>,
    problem: Option<String>,
    selected: usize,
    query: Query,
    start: usize,
    room: usize,
}

enum Gesture {
    Stay,
    Save,
    Discard,
}

impl Settings {
    pub(super) fn intercept(
        settings: &mut Option<Self>,
        event: &Event,
        showing: Showing,
        workspace: Option<&str>,
        reload: Option<&mut Reload>,
    ) -> SettingsEvent {
        let Some(editor) = settings else {
            if showing != Showing::Searching
                && matches!(event, Event::Key(key) if opens_settings(*key))
            {
                *settings = Some(Self::Global(Editor::open(reload.as_deref())));
                return SettingsEvent::Handled;
            }
            if let Some(project) = workspace {
                if matches!(event, Event::Key(key) if key.code == KeyCode::Char('m') && key.modifiers.is_empty())
                {
                    *settings = Some(Self::confirm_observer(project, reload.as_deref()));
                    return SettingsEvent::Handled;
                }
            }
            return SettingsEvent::Pass;
        };
        match event {
            Event::Key(key) => {
                if key.code == KeyCode::Char('c') && key.modifiers == KeyModifiers::CONTROL {
                    return SettingsEvent::Quit;
                }
                let close = match editor {
                    Self::Global(editor) => match editor.key(*key) {
                        Gesture::Stay => false,
                        Gesture::Save => editor.save(reload, chrono::Utc::now()),
                        Gesture::Discard => true,
                    },
                    Self::Observer { toggle, message } => match key.code {
                        KeyCode::Esc | KeyCode::Char('m') => true,
                        KeyCode::Enter => match (toggle, reload) {
                            (Some(toggle), Some(reload)) => {
                                match reload.save_observer_toggle(toggle, chrono::Utc::now()) {
                                    Ok(()) => true,
                                    Err(error) => {
                                        *message = error.to_string();
                                        false
                                    }
                                }
                            }
                            _ => true,
                        },
                        _ => false,
                    },
                };
                if close {
                    *settings = None;
                }
            }
            Event::Pasted(text) => {
                if let Self::Global(editor) = editor {
                    editor.paste(text);
                }
            }
            Event::Scrolled(notch) => {
                if let Self::Global(editor) = editor {
                    editor.scroll(*notch);
                }
            }
            Event::Clicked(_) | Event::AltClicked(_) | Event::CtrlClicked(_) => {}
            _ => return SettingsEvent::Pass,
        }
        SettingsEvent::Handled
    }

    fn confirm_observer(project: &str, reload: Option<&Reload>) -> Self {
        let result = reload
            .ok_or_else(|| anyhow::anyhow!("This Viewer has no configuration path"))
            .and_then(|reload| reload.observer_toggle(project));
        match result {
            Ok(toggle) => {
                let action = if toggle.enabled { "Enable" } else { "Disable" };
                let message = format!(
                    "{action} live OmO observation for {}?\n\nStored Beads claims and normal tracker reads are unchanged.",
                    toggle.project
                );
                Self::Observer {
                    toggle: Some(toggle),
                    message,
                }
            }
            Err(error) => Self::Observer {
                toggle: None,
                message: error.to_string(),
            },
        }
    }

    pub(super) fn draw(&mut self, frame: &mut Frame) {
        match self {
            Self::Global(editor) => editor.draw(frame),
            Self::Observer { toggle, message } => {
                let window = show_window(frame.area());
                let footer = if toggle.is_some() {
                    " Enter confirm · Esc cancel "
                } else {
                    " Esc back "
                };
                let block = window_block()
                    .title(Span::styled("OmO observation", palette::TITLE))
                    .title_bottom(footer);
                let inner = block.inner(window);
                cover(frame, window);
                frame.render_widget(block, window);
                frame.render_widget(
                    Paragraph::new(message.as_str()).wrap(Wrap { trim: true }),
                    inner,
                );
            }
        }
    }
}

impl Editor {
    fn open(reload: Option<&Reload>) -> Self {
        let result = reload
            .ok_or_else(|| anyhow::anyhow!("This Viewer has no configuration path"))
            .and_then(Reload::edit_settings);
        let (draft, problem) = match result {
            Ok(draft) => (Some(draft), None),
            Err(error) => (None, Some(error.to_string())),
        };
        let mut settings = Self {
            draft,
            problem,
            selected: 0,
            query: Query::default(),
            start: 0,
            room: 1,
        };
        settings.select(0);
        settings
    }

    fn select(&mut self, field: usize) {
        self.selected = field;
        self.query = Query::with_text(
            self.draft
                .as_ref()
                .and_then(|draft| draft.fields().get(field))
                .map_or_else(String::new, |field| field.value.clone()),
        );
    }

    fn step(&mut self, notch: Notch, n: usize) {
        let last = self
            .draft
            .as_ref()
            .map_or(0, |draft| draft.fields().len().saturating_sub(1));
        let field = match notch {
            Notch::Up => self.selected.saturating_sub(n),
            Notch::Down => self.selected.saturating_add(n).min(last),
        };
        if field != self.selected {
            self.select(field);
        }
    }

    fn key(&mut self, key: KeyEvent) -> Gesture {
        if opens_settings(key) || key.code == KeyCode::Esc {
            return Gesture::Discard;
        }
        match key.code {
            KeyCode::Enter => return Gesture::Save,
            KeyCode::Down | KeyCode::Tab => self.step(Notch::Down, 1),
            KeyCode::Up | KeyCode::BackTab => self.step(Notch::Up, 1),
            KeyCode::PageDown => self.step(Notch::Down, self.room),
            KeyCode::PageUp => self.step(Notch::Up, self.room),
            KeyCode::Char('u') if key.modifiers == KeyModifiers::CONTROL => {
                self.query = Query::default();
                self.changed();
            }
            _ => {
                if let Some(Typing::Edit(edit)) = typing(key) {
                    if self.query.edit(edit) == Edited::Changed {
                        self.changed();
                    }
                }
            }
        }
        Gesture::Stay
    }

    fn scroll(&mut self, notch: Notch) {
        self.step(notch, 1);
    }

    fn paste(&mut self, text: &str) {
        let text: String = text.chars().filter(|ch| !ch.is_control()).collect();
        self.query.insert_text(&text);
        self.changed();
    }

    fn changed(&mut self) {
        if self
            .draft
            .as_mut()
            .and_then(|draft| draft.set(self.selected, self.query.typed().to_owned()))
            .is_some()
        {
            self.problem = None;
        }
    }

    /// A refused save leaves the draft open, with its input intact.
    fn save(&mut self, reload: Option<&mut Reload>, now: chrono::DateTime<chrono::Utc>) -> bool {
        match (&self.draft, reload) {
            (Some(draft), Some(reload)) => match reload.save_settings(draft, now) {
                Ok(()) => true,
                Err(error) => {
                    self.problem = Some(error.to_string());
                    false
                }
            },
            (None, _) | (_, None) => false,
        }
    }

    fn draw(&mut self, frame: &mut Frame) {
        let window = show_window(frame.area());
        let block = window_block()
            .title(Span::styled("Viewer settings", palette::TITLE))
            .title_bottom(" Enter save · Esc discard ");
        let inner = block.inner(window);
        cover(frame, window);
        frame.render_widget(block, window);
        if inner.is_empty() {
            return;
        }
        let reserved = if self.problem.is_some() { 3 } else { 0 };
        let reserved = reserved.min(inner.height.saturating_sub(1));
        let area = Rect {
            height: inner.height - reserved,
            ..inner
        };
        if let Some(draft) = &self.draft {
            let mut rows = Vec::new();
            let mut section_heading = 0;
            let mut selected = 0;
            let mut previous = None;
            for (index, field) in draft.fields().iter().enumerate() {
                if previous != Some(field.section) {
                    previous = Some(field.section);
                    section_heading = rows.len();
                    rows.push(Line::styled(field.section, palette::TITLE));
                }
                let label = format!("  {} = ", field.key);
                if index == self.selected {
                    selected = rows.len();
                    let (before, after) = self.query.at_cursor();
                    let caret = after
                        .chars()
                        .next()
                        .map_or(" ", |ch| &after[..ch.len_utf8()]);
                    let mut available = usize::from(area.width)
                        .saturating_sub(Span::raw(&label).width() + Span::raw(caret).width());
                    let mut start = before.len();
                    for (at, ch) in before.char_indices().rev() {
                        let width = Span::raw(ch.encode_utf8(&mut [0; 4]) as &str).width();
                        if width > available {
                            break;
                        }
                        available -= width;
                        start = at;
                    }
                    let rest = after.get(caret.len()..).unwrap_or_default();
                    rows.push(Line::from(vec![
                        Span::styled(label, palette::TITLE),
                        Span::raw(&before[start..]),
                        Span::styled(caret, palette::TITLE.add_modifier(Modifier::REVERSED)),
                        Span::raw(rest),
                    ]));
                } else {
                    rows.push(Line::raw(format!("{label}{}", field.value)));
                }
                if index == self.selected && selected < self.start && previous.is_some() {
                    self.start = section_heading;
                }
            }
            self.room = usize::from(area.height);
            if selected >= self.start.saturating_add(self.room) {
                self.start = selected + 1 - self.room;
            }
            frame.render_widget(
                Paragraph::new(rows.into_iter().skip(self.start).collect::<Vec<_>>()),
                area,
            );
        }
        if let Some(problem) = &self.problem {
            let error_area = if self.draft.is_some() {
                Rect {
                    y: area.bottom(),
                    height: reserved,
                    ..inner
                }
            } else {
                inner
            };
            frame.render_widget(
                Paragraph::new(problem.as_str())
                    .style(palette::ATTENTION)
                    .wrap(Wrap { trim: true }),
                error_area,
            );
        }
    }
}
