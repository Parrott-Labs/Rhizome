use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, BorderType, Borders, Clear, Paragraph, Wrap},
};

use crate::app::{App, Mode, NewCardForm};
use crate::models::{Card, LANES};
use crate::theme::*;
use crate::ui::widgets::col;
use crate::utils::dmy;

const CARD_H: u16 = 6; // border + title + client + created + due + border

pub fn render_kanban(frame: &mut Frame, app: &App, area: Rect) {
    let today = chrono::Local::now().date_naive();
    let lanes = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(
            LANES
                .iter()
                .map(|_| Constraint::Ratio(1, LANES.len() as u32)),
        )
        .split(area);

    for (li, (&lane, &lane_area)) in LANES.iter().zip(lanes.iter()).enumerate() {
        let active = li == app.kanban_lane;
        let cards = app.lane_cards(lane);
        let rows = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(1), Constraint::Fill(1)])
            .split(lane_area);

        frame.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled(if active { "▸ " } else { "  " }, fg(BRAND)),
                Span::styled(
                    lane.as_str().to_uppercase(),
                    if active { bold_fg(ACCENT) } else { fg(SUBTLE) },
                ),
                Span::styled(format!(" {}", cards.len()), fg(MUTED)),
            ])),
            rows[0],
        );

        // Scroll so the selected card stays visible
        let fit = (rows[1].height / CARD_H).max(1) as usize;
        let skip = if active {
            app.kanban_card.saturating_sub(fit - 1)
        } else {
            0
        };
        for (slot, (ci, card)) in cards.iter().enumerate().skip(skip).take(fit).enumerate() {
            let selected = active && ci == app.kanban_card;
            let r = Rect {
                y: rows[1].y + slot as u16 * CARD_H,
                height: CARD_H,
                ..rows[1]
            };
            render_card(
                frame,
                card,
                app.client_name(&card.client_id),
                selected,
                card.is_due(today),
                r,
            );
        }
    }

    if let Mode::NewCard(form) = &app.mode {
        render_card_form(frame, form, &app.clients, area);
    }
    if let (Mode::ViewCard, Some(card)) = (&app.mode, app.selected_card()) {
        render_card_detail(
            frame,
            card,
            app.client_name(&card.client_id),
            card.is_due(today),
            area,
        );
    }
}

fn render_card_detail(frame: &mut Frame, card: &Card, client: &str, due: bool, area: Rect) {
    let popup_w = 64u16.min(area.width);
    let popup_h = 16u16.min(area.height);
    let popup = Rect {
        x: area.x + area.width.saturating_sub(popup_w) / 2,
        y: area.y + area.height.saturating_sub(popup_h) / 2,
        width: popup_w,
        height: popup_h,
    };
    let kv = |k: &str, v: String, c| {
        Line::from(vec![
            Span::styled(format!(" {k:<9}"), fg(SUBTLE)),
            Span::styled(v, fg(c)),
        ])
    };
    let opt = |s: &Option<String>| s.as_deref().map(dmy).unwrap_or_else(|| "—".into());
    let mut lines = vec![
        Line::default(),
        kv("client", client.to_string(), CYAN),
        kv("lane", card.lane.as_str().to_string(), TEXT),
        kv("created", dmy(&card.created_at), TEXT),
        kv("due", opt(&card.due), if due { RED } else { TEXT }),
        kv("closed", opt(&card.closed_at), TEXT),
        Line::default(),
        Line::from(Span::styled(
            " DESCRIPTION",
            fg(SUBTLE).add_modifier(Modifier::DIM),
        )),
    ];
    lines.extend(
        card.description
            .as_deref()
            .unwrap_or("—")
            .lines()
            .map(|l| Line::from(Span::styled(format!(" {l}"), fg(TEXT)))),
    );

    frame.render_widget(Clear, popup);
    frame.render_widget(
        Paragraph::new(Text::from(lines))
            .wrap(Wrap { trim: false })
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(fg(if due { RED } else { BRAND }))
                    .title(Span::styled(format!(" {} ", card.title), bold_fg(ACCENT)))
                    .style(Style::default().bg(BG)),
            ),
        popup,
    );
}

fn render_card(
    frame: &mut Frame,
    card: &Card,
    client: &str,
    selected: bool,
    due: bool,
    area: Rect,
) {
    let w = area.width.saturating_sub(2) as usize;
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(if selected {
            BorderType::Thick
        } else {
            BorderType::Plain
        })
        .border_style(fg(if due { RED } else { TEXT }))
        .style(Style::default().bg(if selected { SELECTED_BG } else { BG }));
    let due_line = match &card.due {
        Some(d) => Span::styled(
            format!("due {}", dmy(d)),
            fg(if due { RED } else { SUBTLE }),
        ),
        None => Span::raw(""),
    };
    let lines = vec![
        Line::from(Span::styled(
            col(&card.title, w),
            if selected { bold_fg(ACCENT) } else { fg(TEXT) },
        )),
        Line::from(Span::styled(col(client, w), fg(CYAN))),
        Line::from(Span::styled(
            format!("created {}", dmy(&card.created_at)),
            fg(MUTED),
        )),
        Line::from(due_line),
    ];
    frame.render_widget(Paragraph::new(Text::from(lines)).block(block), area);
}

fn render_card_form(
    frame: &mut Frame,
    form: &NewCardForm,
    clients: &[crate::models::Client],
    area: Rect,
) {
    const LW: usize = 13;
    const VW: usize = 40;
    let popup_w = ((LW + VW + 4) as u16).min(area.width);
    let popup_h = 10u16.min(area.height);
    let popup = Rect {
        x: area.x + area.width.saturating_sub(popup_w) / 2,
        y: area.y + area.height.saturating_sub(popup_h) / 2,
        width: popup_w,
        height: popup_h,
    };

    let title = if form.edit_id.is_some() {
        " edit card "
    } else {
        " new card "
    };
    let mut lines: Vec<Line> = vec![Line::default()];
    for (i, field) in form.fields.iter().enumerate() {
        let focused = i == form.focused;
        let label_style = if field.required {
            fg(ACCENT)
        } else {
            fg(SUBTLE)
        };
        let (val_fg, val_bg) = if focused {
            (TEXT, SURFACE)
        } else {
            (SUBTLE, BG)
        };
        // Typed text, cursor, then (client field only) the rest of the matching name in grey
        let ghost = if i == 1 && focused {
            super::projects::client_ghost(&field.value, clients)
        } else {
            String::new()
        };
        // Single-row input: show line breaks as ↵
        let typed =
            super::projects::tail_chars(&field.value.replace('\n', "↵"), VW.saturating_sub(1));
        let ghost: String = ghost
            .chars()
            .take(VW.saturating_sub(typed.chars().count() + 1))
            .collect();
        let used = typed.chars().count() + usize::from(focused) + ghost.chars().count();
        let mut row = vec![
            Span::styled(format!(" {:<LW$}", field.label), label_style),
            Span::styled(typed, Style::default().fg(val_fg).bg(val_bg)),
            Span::styled(
                if focused { "█" } else { "" },
                Style::default().fg(ACCENT).bg(val_bg),
            ),
            Span::styled(ghost, Style::default().fg(MUTED).bg(val_bg)),
            Span::styled(
                " ".repeat(VW.saturating_sub(used)),
                Style::default().bg(val_bg),
            ),
        ];
        if i == 2 && field.value.is_empty() && !focused {
            row.truncate(1);
            row.push(Span::styled(
                format!("{:<VW$}", "YYYY-MM-DD"),
                fg(MUTED).add_modifier(Modifier::DIM),
            ));
        }
        lines.push(Line::from(row));
    }
    lines.push(Line::default());
    lines.push(match &form.error {
        Some(err) => Line::from(Span::styled(format!(" ✗ {err}"), fg(RED))),
        None => Line::from(vec![
            Span::styled(" Tab", Style::default().fg(ACCENT).bg(BORDER)),
            Span::styled(" next  ", fg(SUBTLE)),
            Span::styled("S+Enter", Style::default().fg(ACCENT).bg(BORDER)),
            Span::styled(" newline  ", fg(SUBTLE)),
            Span::styled("Ctrl+s", Style::default().fg(ACCENT).bg(BORDER)),
            Span::styled(" save  ", fg(SUBTLE)),
            Span::styled("Esc", Style::default().fg(ACCENT).bg(BORDER)),
            Span::styled(" cancel", fg(SUBTLE)),
        ]),
    });

    frame.render_widget(Clear, popup);
    frame.render_widget(
        Paragraph::new(Text::from(lines)).block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(fg(BRAND))
                .title(Span::styled(title, bold_fg(ACCENT)))
                .style(Style::default().bg(BG)),
        ),
        popup,
    );
}
