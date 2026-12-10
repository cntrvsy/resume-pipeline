# Resume Pipeline

![PR: not welcome](https://img.shields.io/badge/PR:-not_welcome-red?logo=github) ![fork: welcome](https://img.shields.io/badge/fork:-welcome-brightgreen?logo=github)

A Terminal User Interface (TUI) & CLI application built with **Ratatui** for generating targeted, zero-drift resumes from YAML data sources. Exports professional PDFs using **Typst**.

![resume_pipeline_vid](https://github.com/user-attachments/assets/7cc5fd6d-a41c-4e28-9174-e3769559cfd8)

## Quick Start

### Installation

#### Linux AppImage (Recommended for Gear Lever / One-Click Icon)
1. Download `resume-pipeline-x86_64.AppImage` and `resume-data.zip` from [Releases](https://github.com/cntrvsy/resume-pipeline/releases).
2. Unzip `resume-data.zip` into the same directory as the AppImage (or your working directory) so `data/` is available:
   ```bash
   chmod +x resume-pipeline-x86_64.AppImage
   unzip resume-data.zip
   ```
3. Integrate `resume-pipeline-x86_64.AppImage` with **Gear Lever** (or run `./resume-pipeline-x86_64.AppImage` directly; pass `APPIMAGE_EXTRACT_AND_RUN=1` in headless/container environments without FUSE).

#### Standalone Binary (macOS / Windows)
1. Download the platform binary and `resume-data.zip` from [Releases](https://github.com/cntrvsy/resume-pipeline/releases).
2. Unzip `resume-data.zip` into the same directory as the executable and run it.

### Building from Source

```bash
git clone https://github.com/cntrvsy/resume-pipeline
cd resume-pipeline
cargo run --release
```

## Features

- **Granular Control**: Toggle individual bullet points and sections on the fly.
- **Dynamic Profiles**: Quickly switch between multiple job titles and summaries.
- **YAML Driven**: Maintain your master resume data in simple, version-controllable YAML files.
- **AI Selection Presets (Zero Content Drift)**: Enforce 100% truthful item selection from `data/*.yaml` using keyword/substring matching.
- **Bundled Agent Skill (`tailor-cv`)**: Ships with `.agents/skills/tailor-cv/SKILL.md` and `data/career_rules.md` for eligibility triage, automated `--validate --json` repair loops, cliché linting, and headless PDF export in agentic IDEs.
- **Tailored Cover Letters**: Generate professional, matching single-page cover letters without AI cliches, directly aligned to company mission and context.
- **Decoupled Document Export**: Export resume only, cover letter only, or both simultaneously with collision-free naming.
- **Non-Interactive Batch Mode**: Headless PDF generation for scripts and automated pipelines.
- **Typst Integration**: High-quality PDF generation via custom templates.

## AI Tailored Resume & Cover Letter Workflow

You can use any LLM (e.g. Gemini, ChatGPT, Claude) to analyze a target **Job Description**, match it against your `data/*.yaml` source files, and generate a tailored selection preset file:

```bash
# 1. Discover the selection preset schema
resume-pipeline --dump-schema > preset_schema.yaml

# 2. Have your AI generate a tailored preset (e.g. data/presets/job_match.yaml)

# 3. Export both Resume and Cover Letter headlessly:
resume-pipeline --preset data/presets/job_match.yaml --export data/output/

# OR export specific documents:
resume-pipeline --preset data/presets/job_match.yaml --doc resume --export data/output/
resume-pipeline --preset data/presets/job_match.yaml --doc cover-letter --export data/output/

# OR launch TUI with AI pre-selections for visual review:
resume-pipeline --preset data/presets/job_match.yaml
```

### Manual & Human-in-the-Loop Usage

AI generation is completely optional. Because presets are plain-text YAML files, you can write or edit them manually:

1. **Manual Authoring**: Create or copy a preset file (e.g. `data/presets/company_name.yaml`) in any text editor (VS Code, Neovim, etc.):
   ```yaml
   job_title: "Fullstack Engineer"
   cover_letter:
     company: "Acme Corp"
     recipient: "Platform Engineering Team"
     date: "auto" # Resolves to current system date
     paragraphs:
       - "When I read about Acme Corp's work on event-driven infrastructure, it immediately resonated with my background..."
       - "In my previous role, I reduced latency by 40% using Redis caching strategies..."
       - "I'd welcome the chance to discuss how my hands-on background can support the team's engineering goals."
     sign_off: "Sincerely,"
   ```
2. **Human Review Before Compilation**: When an AI drafts a preset for you, you retain 100% human oversight. Simply open the generated YAML file, tweak or rewrite any sentences, remove unwanted fluff, and then run:
   ```bash
   resume-pipeline --preset data/presets/company_name.yaml --export data/output/
   ```

### Bundled Agent Skill (Recommended for Agentic IDEs)

`resume-data.zip` and this repository ship with a ready-to-use workspace skill at [`.agents/skills/tailor-cv/SKILL.md`](.agents/skills/tailor-cv/SKILL.md) plus customizable personal constraints in [`data/career_rules.md`](data/career_rules.md).

In agentic coding environments (Google Antigravity, Claude Code, Cursor, Codex, etc.), open the directory containing your `resume-pipeline` binary, `data/`, and `.agents/`, then paste any job description (or invoke `/tailor-cv`). The skill automatically:

1. **Triages Eligibility (`HARD BLOCK` / `STRETCH` / `CLEAR FIT`)** against `data/profile.yaml`, `data/education.yaml`, `data/experience.yaml`, and `data/career_rules.md` before wasting time on ineligible roles.
2. **Discovers Schema & Items** via `--dump-schema` and `--list-items`.
3. **Drafts & Lints** `data/presets/<company>_<role>.yaml` (enforcing zero content drift and grepping out AI clichés).
4. **Validates & Repairs** via `--validate --json` until all items match and page budgets pass.
5. **Compiles & Inspects** final PDFs in `data/output/`.

### System Prompt Template for AI Agents

#### Option A: Coding Agents without `.agents/skills/` Support

Paste this prompt along with the job description into any terminal-enabled coding agent:

```markdown
You are an expert technical career strategist and resume curator operating inside this workspace.
I am applying for the following job:
"""
[PASTE JOB DESCRIPTION HERE]
"""

### End-to-End Workflow (Execute All Steps Using resume-pipeline)

1. **Triage Eligibility First**: Read `data/profile.yaml`, `data/education.yaml`, `data/experience.yaml`, `data/projects.yaml`, `data/jobtitles.yaml`, and `data/career_rules.md` (if present). If the candidate hits a hard statutory, enrollment, visa, clearance, or severe seniority disqualifier, STOP and explain why before generating files.
2. **Discover Schema & Items**: Run `./resume-pipeline --dump-schema` and `./resume-pipeline --list-items` (or `resume-pipeline` on PATH).
3. **Draft & Save Selection Preset**: Write `data/presets/<company>_<role>.yaml` (lowercase `snake_case`). Remember `bullets:` are 4-8 word verbatim substring filters copied from `--list-items`, NOT rewritten sentences. Keep `target_company` identical to `cover_letter.company`, and set `cover_letter.recipient` to a name or team without a comma/title suffix.
4. **Lint & Validate Loop**: Check the preset for banned AI cliches (`delve`, `foster`, `pivotal`, `spearhead`, `beacon`, `seamless`, `leverage`, `synergy`, `thrilled`, `testament`, `proven track record`, `unique blend`, em-dashes), then run `resume-pipeline --preset data/presets/<company>_<role>.yaml --validate --json` and fix any missing matches or page overflows until `warnings` is `[]` and `layout.status` is `"ok"`.
5. **Export & Verify**: Run `resume-pipeline --preset data/presets/<company>_<role>.yaml --export data/output/`, inspect the compiled PDF(s) if supported, and report the preset path, PDF path(s), and validation summary.
```

#### Option B: Chat-Only Web LLMs (No Terminal / File Access)

If using a browser chat without terminal tools, paste your `data/*.yaml` files + `resume-pipeline --dump-schema` output alongside the job description and ask the model to:

> `Output ONLY valid YAML matching resume-pipeline --dump-schema using verbatim bullet substrings from data/*.yaml, with zero invented skills or AI cliches.`

## CLI Commands & Flags

| Flag                    | Description                                                                       |
| :---------------------- | :-------------------------------------------------------------------------------- |
| `-p`, `--preset <FILE>` | Load a Selection Preset YAML file and apply pre-selections                        |
| `-j`, `--job <TITLE>`   | Quick job title selection override                                                |
| `-e`, `--export [PATH]` | Run headlessly and export compiled PDF(s) directly                                |
| `--doc <TYPE>`          | Document to export: `resume`, `cover-letter`, `both`, or `auto` (default: `auto`) |
| `--dump-schema`         | Print machine-readable YAML preset schema for AI discovery                        |
| `--dump-screen`         | Render initial TUI frame to stdout as ASCII text for inspection                   |
| `--list-items`          | List all selectable job titles, projects, education, and experience bullets       |
| `-c`, `--validate`      | Dry-run preset validation without compiling PDF or launching TUI                  |
| `--lint`                | Lint preset prose (200–260 word cover letter, clichés, em-dashes, salutation)     |
| `--json`                | Output machine-readable JSON status and diagnostics                               |
| `--window`              | Launch TUI in a dedicated floating terminal window (`112×30`)                     |
| `--install-desktop`     | Install XDG `.desktop` entry and `hicolor` icons to `~/.local/share`              |
| `--uninstall-desktop`   | Remove XDG `.desktop` entry and `hicolor` icons from `~/.local/share`             |

## Compositor Window Rules (Wayland)

When launched with `resume-pipeline --window` (or via its [`.desktop` entry](assets/io.github.resume_pipeline.desktop)), the dedicated terminal window uses `app-id` / `class` = `io.github.resume_pipeline` (`112×30` cells):

### Niri (`~/.config/niri/config.kdl`)
```kdl
window-rule {
    match app-id="io.github.resume_pipeline"
    open-floating true
}
```

### Hyprland (`~/.config/hypr/hyprland.conf`)
```ini
windowrulev2 = float, class:^(io\.github\.resume_pipeline)$
```

### Sway (`~/.config/sway/config`)
```sway
for_window [app_id="io.github.resume_pipeline"] floating enable
```

## Keyboard Shortcuts

| Key                    | Action                                |
| :--------------------- | :------------------------------------ |
| `Enter`                | Proceed / Generate PDF                |
| `Backspace`            | Previous screen                       |
| `Space`                | Toggle item inclusion                 |
| `j` / `k` or `↑` / `↓` | Navigate selection                    |
| `e` / `→`              | Drill down into bullets               |
| `e` / `p`              | Toggle Email / Phone (Profile screen) |
| `q`                    | Quit                                  |

## Project Structure

```text
.
├── .agents/
│   └── skills/
│       └── tailor-cv/
│           └── SKILL.md                   # Bundled AI agent tailoring & eligibility skill
├── data/
│   ├── career_rules.md                    # Optional personal visa, stack & hygiene rules
│   ├── profile.yaml                       # Personal info
│   ├── experience.yaml                    # Work history (toggable bullets)
│   ├── jobtitles.yaml                     # Titles & summaries
│   ├── presets/                           # AI selection presets (.yaml)
│   └── templates/
│       ├── default_resume_template.typ       # Resume Typst template
│       └── default_cover_letter_template.typ # Matching Cover Letter template
├── output/                                # Generated PDFs
└── src/                                   # Rust source code
```

## AI Usage Disclosure (0rwx Framework)

<p align="center">
  <a href="https://0rwx.com/">
    <img src="assets/AI-W-light.svg" width="60" height="60" alt="0rwx AI:W - Assisted / Human Reviewed" />
  </a>
  <br />
  <strong>Level AI:W — Assisted / Human Reviewed</strong>
  <br />
  <em>Standardized AI transparency notation (<a href="https://0rwx.com/">0rwx.com</a>)</em>
</p>

Resume Pipeline is developed following the **[0rwx framework](https://0rwx.com/)** at level **AI:W (Assisted / Human Reviewed)**:

- **AI Pair Programming**: Architectural prototyping, Ratatui TUI screens, CLI preset workflows, SVG/XDG desktop packaging scaffolds, and documentation updates were conducted in pair programming sessions with **Google Antigravity** and **Gemini** models.
- **Human Engineering & Verification**: All YAML selection matching, zero-drift preset validation, embedded Typst PDF compilation templates, and unit test suites (32 Rust tests) are directed, reviewed, and verified by human engineering.

## 📄 License

MIT © 2026 [frstudios.co.ke](https://frstudios.co.ke). Forking is welcome; pull requests are not currently accepted.
