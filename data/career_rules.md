# Personal Career & Tailoring Rules (Optional)

Customize this file so AI agents (using `.agents/skills/tailor-cv/SKILL.md`) know your real-world eligibility constraints, stack honesty boundaries, and project preferences before generating an application.

## 1. Work Authorization & Location
- **Base Location:** Edit to match `data/profile.yaml` (e.g., `London, UK — open to UK relocation and remote roles`).
- **Work Authorization / Visa:** Document your right-to-work status, visa expiry date (if applicable), and whether you require employer sponsorship.
- **Hard Blocks to Flag (`HARD BLOCK`):**
  - Roles requiring active security clearance or citizenship you do not hold.
  - Apprenticeships or student internships whose funding/enrollment rules exclude your current degree status.
  - Roles outside your target seniority band (e.g., Staff/Principal roles if targeting Junior/Mid).

## 2. Stack Honesty Boundaries (Zero Drift)
- **Primary Strengths:** List technologies you can comfortably defend in a live technical interview.
- **Secondary / Do Not Over-Claim:** List technologies where you have only introductory familiarity (e.g., `"React (Working Knowledge)"`) and tools you want the agent to address as "eager to ramp up on" in cover letters rather than adding to `skills:`.

## 3. Project & Formatting Preferences
- **Project Hygiene:** Note any older or academic projects in `data/projects.yaml` that should only be selected for specific role types (e.g., BI dashboards only for Data Analyst roles).
- **Date & Page Defaults:** Specify preferred cover-letter date format (e.g., UK `"10 December 2026"` vs `"auto"` US format) and preferred resume page limit (`1` or `2`).
