<img width="1267" height="462" alt="Rhizome logo" src="https://github.com/user-attachments/assets/a8844151-2b87-446e-bb16-318d11a0b16b" />

# Rhizome

**A local-first CRM that lives in your terminal.** Clients, projects, hours and tasks, in plain files on your own disk.

[![Rhizome demo: finding a client, starting a timer and moving a kanban card](assets/rhizome-demo.gif)](assets/rhizome-demo.mp4)

<sub>25 seconds, using made-up clients. [Watch it in full quality](assets/rhizome-demo.mp4).</sub>

## Why

Our client admin was spread across lists, shared notes, a spreadsheet and WhatsApp. The CRMs we looked at took too many clicks to tell us too little. We already work in the terminal, so we built one that fits there.

Rhizome is for developers, freelancers and small technical studios who want to see what's going on and what comes next.

## What it does

### See what needs you

![The dashboard with hours per client, project status and upcoming milestones](assets/dashboard.png)

Hours per client this week and month, project status, and what's due next. Clients you haven't spoken to in 30 days show up as a reminder.

### Track time with one key

![A project with its budget and milestones, and a running timer in the top bar](assets/timer.png)

Press `t` to start and `t` to stop. The hours are filled in for you to confirm. The timer keeps running after you quit.

### Move work forward

![The kanban board with five lanes: inbox, todo, doing, waiting and done](assets/kanban.png)

One board for all your clients, with five lanes from inbox to done. Cards that are due turn red.

### Remember every conversation

Log emails, calls and meetings per client, so you always know what was agreed and when.

## Your data

- **Plain TOML files.** Read them, back them up or put them in git.
- **No account, no cloud, no telemetry.** The only network request is a check for new releases on GitHub, about once a day.

| System  | Location |
|---------|----------|
| Linux   | `~/.local/share/rhizome` |
| macOS   | `~/Library/Application Support/com.ParrottLabs.Rhizome` |
| Windows | `%APPDATA%\ParrottLabs\Rhizome\data` |

> [!WARNING]
> Rhizome is pre-1.0 and changes often. Back up this folder before you update.

## Install

You need [Rust](https://rustup.rs) 1.88 or newer.

```sh
cargo install --locked rhizome-tui
```

Then run `rhizome`. To update, run the install command again.

Installed 0.4.0 or older from GitHub? Run `cargo uninstall rhizome` first. Your data stays where it is.

## Get started

1. Press `2`, then `n`, to add a client.
2. Press `3`, then `n`, to add a project for that client.
3. Press `t` to start the timer.

In a form, `Tab` moves to the next field, `Ctrl+s` saves and `Esc` cancels.

## Keys

**Anywhere**

| Key | Action |
|-----|--------|
| `1` `2` `3` `4` | Dashboard, clients, projects, kanban |
| `/` | Search clients and projects |
| `t` | Start or stop the timer |
| `j` `k` | Move down or up |
| `gg` `G` | First or last item |
| `Esc` | Back |
| `q` or `:q` | Quit |

**Clients and projects**

| Key | Action |
|-----|--------|
| `n` `e` `d` | New, edit, delete |
| `c` | Contact log (clients) |
| `l` | Hour log (projects) |

**Kanban**

| Key | Action |
|-----|--------|
| `h` `l` | Previous or next lane |
| `H` `L` | Move the card to the previous or next lane |
| `n` `e` `v` `d` | New, edit, view, delete |

Outside the projects view, `t` resumes the project you timed last.

## Planned

- Prebuilt binaries
- Client and project notes
- Export
- Config file
- Quick edits from the command line
- Documentation
- Optional paid sync

Missing something, or found a bug? [Open an issue](https://github.com/Parrott-Labs/Rhizome/issues).

## License

[Apache 2.0](LICENSE). Made by [Parrott](https://parrott.nl), a design and development studio in the Netherlands.
