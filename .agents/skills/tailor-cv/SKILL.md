---
name: tailor-cv
description: >-
  Triages job-description eligibility and fit, then tailors a zero-drift CV and
  optional one-page cover letter end-to-end using the local resume-pipeline CLI
  binary. Use this skill whenever the user pastes a job description, asks
  whether a role is worth applying for, or asks to generate, validate, or export
  a tailored resume or cover letter.
---

# Tailor CV & Cover Letter (`resume-pipeline`)

Execute this workflow in strict order from **Step 0** to **Step 5**. Never stop at printing raw YAML unless the user explicitly asks for YAML text only.

---

## Binary Resolution

Run all commands from the directory that contains `data/`. Resolve the CLI binary (`$RP_BIN`) in this exact order:

1. `./resume-pipeline`
2. `./resume-pipeline-x86_64.AppImage` / `./resume-pipeline-macos-silicon` / `./resume-pipeline-windows-x86_64.exe`
3. `resume-pipeline` (on `PATH`)
4. `./target/release/resume-pipeline`

---

## Step 0: Read Source Data & Triage Eligibility (Gatekeeper)

Before generating any preset, read:
- `data/profile.yaml`, `data/education.yaml`, `data/experience.yaml`, `data/projects.yaml`, `data/jobtitles.yaml`
- `data/career_rules.md` (if present — treat every rule in this file as mandatory)

Evaluate the target Job Description (JD) against the candidate's actual records across **four checks**:

1. **Statutory / Program Eligibility:** Check for hard exclusions (e.g., apprenticeships barring candidates who already hold a degree in the same subject; internships requiring active university enrollment when already graduated; security clearances requiring citizenship not held in `profile.yaml`).
2. **Work Authorization & Visa Duration:** Check whether `profile.yaml` (`citizenship` / location) satisfies the JD's country, sponsorship policy, and contract duration.
3. **Seniority Alignment:** Flag Staff/Principal/Lead/Senior roles requiring 5+ years of commercial leadership if `experience.yaml` reflects entry/junior/mid tenure.
4. **Technical Stack Overlap:** Check whether the candidate satisfies core mandatory skills or whether the JD welcomes adjacent languages/frameworks.

Classify into **one of three outcomes**:
- **`HARD BLOCK`** (statutory/funding/enrollment/clearance/hard-visa disqualifier, or severe Lead/Staff mismatch): **STOP immediately.** Do NOT create a preset or export PDFs. Explain the exact disqualifying clause(s) concisely and suggest better-fitting role titles at that employer (unless the user explicitly replies asking to generate anyway).
- **`STRETCH`** (e.g., cross-border role requiring visa sponsorship, or missing one secondary framework): Proceed through Steps 1–5 and add a 1–2 line heads-up in the final report.
- **`CLEAR FIT`**: Proceed directly through Steps 1–5.

---

## Step 1: Run CLI Discovery

Run both commands and capture their exact output:

```bash
$RP_BIN --dump-schema
$RP_BIN --list-items
```

---

## Step 2: Draft & Save Selection Preset

Write `data/presets/<company>_<role>.yaml` (lowercase `snake_case`). Obey every invariant below:

### Critical Invariants (Read Carefully)

1. **Bullets Are Substring Filters, NOT Rewritten Sentences:**
   `projects[].bullets` and `experience[].bullets` perform case-insensitive substring matching against `data/*.yaml`. Copy **4–8 consecutive words verbatim** from `--list-items`. Never paraphrase or invent bullets.
   ```yaml
   # BAD (paraphrased — will fail --validate):
   bullets:
     - "Built automated unit tests using Vitest"

   # GOOD (exact substring copied from --list-items):
   bullets:
     - "sub-second latency"
   ```
2. **Zero Content Drift:** Only include skills, tools, metrics, and dates verifiable in `data/*.yaml`. If a JD asks for a tool the candidate lacks, do **not** add it to `skills:`; address willingness to learn it honestly in `cover_letter.paragraphs`.
3. **Exact `job_title`:** Copy `job_title` verbatim from `=== SELECTABLE JOB TITLES ===` in `--list-items`.
4. **Matching Company Filenames:** Set `target_company` and `cover_letter.company` to the **exact same string** so exported Resume and Cover Letter PDF filenames match.
5. **Clean Cover-Letter Salutation (`recipient`):** The template renders `Dear <recipient>,`. Set `recipient` to a person's name (`"Jane Doe"`) OR a team name (`"Platform Engineering Hiring Team"`), **never** `"Name, Title"`.
6. **Layout & Page Budget:**
   - Put `projects` before `experience` in `layout.section_order` when projects are the strongest hook (e.g., AI research, open-source systems, graduate schemes); put `experience` before `projects` for commercial software/platform roles.
   - Default to `max_pages: 2` (or `1` if requested) and `max_cover_letter_pages: 1`.
   - Select 3–4 relevant projects and 5–8 bullets for the primary role (3–4 for earlier roles).

### Cover Letter Structure & Anti-AI-ese Rules

When generating `cover_letter:`:
- **`subject`:** Match the exact advertised role title (include Job ID if listed).
- **`date`:** Use clean local format (e.g., `"10 December 2026"` for UK/Europe) or `"auto"` for US format.
- **`paragraphs`:** 3–4 crisp paragraphs (**200–260 words total**, strictly 1 page):
  1. **Direct Hook:** Name the concrete engineering or business problem in plain language and state why you are applying. Do not open with hollow pleasantries or paraphrase the JD in buzzwords.
  2. **Concrete Proof:** Cite 1–2 verifiable systems from `experience.yaml` or `projects.yaml` with exact metrics.
  3. **Team, Stack & Logistics Fit:** Connect testing/operational discipline, address any stack ramp-up honestly, and state location/relocation/right-to-work details from `profile.yaml` when helpful.
  4. **Closing:** One short, direct sentence.
- **Banned Clichés & Punctuation:** Never use em-dashes (`—`), never use `"It's not just X, it's Y"` contrast formulas, and never use: `delve`, `foster`, `pivotal`, `spearhead`, `beacon`, `seamless`, `leverage`, `synergy`, `thrilled`, `testament`, `proven track record`, `unique blend`, or `I am writing to express`.

---

## Step 3: Mechanical Lint & Validate Loop (Max 3 Passes)

Run unified validation and prose linting:

```bash
$RP_BIN --preset data/presets/<company>_<role>.yaml --validate --lint --json
```

*(If running an older binary without `--lint`, fall back to `grep -inE "delve|foster|pivotal|spearhead|beacon|seamless|leverage|synergy|thrilled|testament|proven track record|unique blend|writing to express" data/presets/<company>_<role>.yaml || true` before `--validate --json`.)*

Apply this exact repair table until `warnings` is `[]`, `layout.status` is `"ok"`, and `lint.status` is `"ok"`:

| JSON Diagnostic Failure | Exact Fix |
| :--- | :--- |
| `job_title.matched == false` or wrong `selected` | Replace `job_title` with an exact string from `=== SELECTABLE JOB TITLES ===`. |
| `projects.missing` non-empty | Replace with an exact project title substring from `--list-items`. |
| `project_bullets.missing` or `experience_bullets.missing` non-empty | Replace each missing query with a 4–6 word verbatim substring copied from `--list-items`. |
| `layout.resume_overflow == true` | Remove 1–2 least-relevant bullets from `projects` or `experience` and re-validate. |
| `layout.cover_letter_overflow == true` | Shorten `cover_letter.paragraphs` below 240 total words and re-validate. |
| `lint` issue `banned_cliche` or `em_dash` | Rewrite the flagged field in plain English without clichés or em-dashes (`—`). |
| `lint` issue `cover_letter_word_count` | Adjust `cover_letter.paragraphs` to 200–260 total words. |
| `lint` issue `recipient_comma` | Remove the comma/title suffix from `cover_letter.recipient`. |
| `lint` issue `company_mismatch` | Make `target_company` and `cover_letter.company` identical. |

---

## Step 4: Export PDFs

Compile headlessly (add `--doc resume` or `--doc cover-letter` only if the user asked for a single document):

```bash
$RP_BIN --preset data/presets/<company>_<role>.yaml --export data/output/
```

---

## Step 5: Visual QA & Final Report

1. **If your environment can read PDFs/images** (e.g., `read_file` on `.pdf`): open every generated PDF in `data/output/` and check for awkward line wraps, orphaned headings, or uneven page balance; tighten the preset and re-export if needed.
2. **If your environment is text-only**: confirm Step 3 (`warnings: []`, `layout.status == "ok"`, `lint.status == "ok"`, and all requested counts equal matched counts).
3. Report concisely:
   - Clickable paths to the preset YAML and exported PDF(s)
   - Validation summary (matched counts + page counts)
   - Any `STRETCH` or application-portal note discovered in Step 0.
