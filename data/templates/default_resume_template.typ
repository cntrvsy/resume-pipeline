// 1. DATA & CONFIG
#import sys: inputs

// Define fallback data for when editing in VS Code / Previewing
#let fallback_data = (
  profile: (
    name: "Alex River",
    email: "alex.river@example.com",
    phone: "+44 7700 900123",
    url: "linkedin.com/in/alexriver",
    website: "github.com/alexriver",
    location: "London, UK (Open to Relocation)",
    citizenship: "UK Right to Work",
  ),
  job_title: "Full-Stack Software Engineer",
  professional_summary: "Full-Stack Software Engineer with commercial experience shipping resilient TypeScript web applications, edge APIs, and Rust developer tooling.",
  skills: (
    Languages: ("TypeScript", "Rust", "Python", "SQL"),
    "Backend & APIs": ("Node.js", "Hono", "RESTful APIs", "Valibot"),
    "Cloud & DevOps": ("Cloudflare Workers", "Docker", "Linux", "GitHub Actions CI/CD", "PostgreSQL"),
  ),
  education: (
    (school: "University of Tech", degree: "M.Sc. Computer Science (Distinction)", status: "Graduated Aug 2026"),
  ),
  experience: (
    (
      role: "Full-Stack Software Developer",
      company: "CloudScale Systems",
      location: "Remote",
      date: "JUNE 2023 - PRESENT",
      summary: "Architected and maintained customer-facing booking and billing services.",
      bullets: (
        "Reduced p99 API latency by 40% through composite indexing and SQL-backed aggregations.",
        "Implemented automated Playwright E2E and Vitest unit test suites in CI.",
      ),
    ),
  ),
  projects: (
    (
      title: "Distributed Task Scheduler",
      tech_stack: ("Rust", "PostgreSQL", "Docker"),
      url: "github.com/ariver/task-master",
      bullets: (
        "Engineered a job queue handling 10k+ concurrent jobs with sub-50ms dispatch latency.",
        "Implemented exponential-backoff retry policies and transactional job persistence.",
      ),
    ),
  ),
)

#let resume_data = if "profile" in inputs { inputs } else { fallback_data }

// STYLING DESIGN TOKENS (Clean, ATS-safe corporate palette)
#let primary_color = rgb("#111827")   // Near-black for strong headings
#let accent_color = rgb("#1d4ed8")    // Crisp cobalt blue
#let secondary_color = rgb("#4b5563") // Slate gray for metadata/dates
#let muted_rule = rgb("#d1d5db")      // Subtle divider gray
#let body_color = rgb("#1f2937")      // High-contrast readable body text

#set document(
  title: resume_data.profile.name + " - " + resume_data.at("job_title", default: "CV"),
  author: resume_data.profile.name,
)

#set page(
  paper: "a4",
  margin: (x: 0.48in, top: 0.46in, bottom: 0.50in),
  footer-descent: 0.22in,
  footer: context {
    let total = counter(page).final().first()
    if total > 1 {
      align(right, text(size: 8pt, fill: secondary_color)[
        #resume_data.profile.name  ·  Page #counter(page).display("1 of 1", both: true)
      ])
    }
  },
)

// Note: Embedded font family is Liberation Sans (Regular, Bold, Italic, BoldItalic only)
#set text(
  font: "Liberation Sans",
  lang: "en",
  size: 9.2pt,
  fill: body_color,
  weight: "regular",
)

#set par(leading: 0.50em, justify: false)

// 2. HELPERS & COMPONENTS

#let skill_category_rank(cat) = {
  let c = lower(cat)
  if c.contains("language") { "0" }
  else if c.contains(regex("\\b(ai|slm|ml|llm)\\b")) { "1" }
  else if c.contains("full-stack") or c.contains("backend") or c.contains("frontend") or c.contains("web") { "2" }
  else if c.contains("agentic") or c.contains("interactive") or c.contains("systems") or c.contains("data") or c.contains("bi") or c.contains("analytics") { "3" }
  else if c.contains("database") or c.contains("storage") or c.contains("cloud") or c.contains("infra") or c.contains("container") or c.contains("docker") { "4" }
  else if c.contains("test") or c.contains("quality") or c.contains("reliab") or c.contains("deliver") or c.contains("perf") or c.contains("prod") or c.contains("process") { "5" }
  else { "6" }
}

#let bullet_list(items) = {
  set list(
    marker: move(dy: 0.35pt, text(fill: accent_color, size: 7.5pt)[#sym.bullet]),
    indent: 0.7em,
    body-indent: 0.45em,
    spacing: 0.34em,
  )
  for point in items {
    list.item[#point]
  }
}

#let header_component(profile, job_title) = {
  let contact_row = ()
  if profile.at("phone", default: "") != "" { contact_row.push(profile.phone) }
  if profile.at("email", default: "") != "" { contact_row.push(link("mailto:" + profile.email)[#profile.email]) }
  if profile.at("url", default: "") != "" { contact_row.push(link("https://" + profile.url)[#profile.url]) }
  if profile.at("website", default: "") != "" { contact_row.push(link("https://" + profile.website)[#profile.website]) }

  let meta_row = ()
  if profile.at("location", default: "") != "" { meta_row.push(profile.location) }
  if profile.at("citizenship", default: "") != "" { meta_row.push(profile.citizenship) }

  align(center)[
    #text(size: 20pt, weight: "bold", fill: primary_color)[#profile.name] \
    #v(2pt)
    #if job_title != "" and job_title != "N/A" [
      #text(size: 10.5pt, weight: "bold", fill: accent_color, tracking: 0.03em)[#job_title] \
      #v(3pt)
    ]
    #if contact_row.len() > 0 [
      #text(size: 8.5pt, fill: secondary_color)[#contact_row.join("  |  ")]
    ]
    #if meta_row.len() > 0 [
      \
      #v(1pt)
      #text(size: 8.4pt, fill: secondary_color)[#meta_row.join("  |  ")]
    ]
  ]
  v(5pt)
}

#let summary_component(summary) = {
  if summary != "" and summary != "N/A" {
    v(2pt)
    text(size: 9.2pt, fill: body_color)[#summary]
    v(3pt)
  }
}

#let section_title(title) = block(breakable: false, sticky: true, width: 100%)[
  #v(7pt)
  #text(size: 10pt, weight: "bold", fill: accent_color, tracking: 0.04em)[#upper(title)]
  #v(1.5pt)
  #line(length: 100%, stroke: 0.6pt + muted_rule)
  #v(1.5pt)
]

#let skills_component(skills) = {
  if skills != none and skills != (:) {
    section_title("Technical Skills")
    let ordered = skills.pairs().sorted(key: p => skill_category_rank(p.at(0)) + "_" + p.at(0))
    let cells = ()
    for (category, items) in ordered {
      cells.push(text(size: 9pt, weight: "bold", fill: primary_color)[#category:])
      cells.push(text(size: 9pt, fill: body_color)[#items.join(", ")])
    }
    grid(
      columns: (auto, 1fr),
      column-gutter: 1em,
      row-gutter: 3.5pt,
      ..cells,
    )
    v(2pt)
  }
}

#let edu_item(degree, school, status) = block(breakable: false, width: 100%)[
  #v(2pt)
  #grid(
    columns: (1fr, auto),
    column-gutter: 1.2em,
    [#text(weight: "bold", fill: primary_color)[#school]#if degree != "" [ — #text(fill: body_color)[#degree]]],
    text(size: 8.8pt, fill: secondary_color)[#status],
  )
  #v(2pt)
]

#let work_item(role, company, location, date, summary, highlights, url: none) = {
  block(breakable: false, sticky: true, width: 100%)[
    #v(2.5pt)
    #grid(
      columns: (1fr, auto),
      column-gutter: 1em,
      [
        #text(weight: "bold", size: 9.8pt, fill: primary_color)[#role]#if company != "" [ #text(fill: accent_color, weight: "bold")[\@ #company]]#if location != "" [#text(fill: secondary_color)[, #location]]
      ],
      text(size: 8.6pt, weight: "bold", fill: secondary_color)[#date],
    )
    #if summary != "" [
      #v(1.5pt)
      #text(size: 8.9pt, style: "italic", fill: secondary_color)[#summary]
    ]
  ]

  if highlights != none and highlights != () {
    v(2.5pt)
    bullet_list(highlights)
    v(2pt)
  }
}

#let project_item(title, tech_stack, bullets, url: none, summary: none, description: none) = block(breakable: false, width: 100%)[
  #v(3pt)
  #grid(
    columns: (1fr, auto),
    column-gutter: 1em,
    text(weight: "bold", size: 9.6pt, fill: primary_color)[#title],
    [
      #if url != none and url != "" [
        #link("https://" + url)[#text(size: 8.3pt, fill: accent_color)[#url]]
      ]
    ],
  )

  #if tech_stack != none and tech_stack != () [
    #v(1pt)
    #text(size: 8.4pt, style: "italic", fill: secondary_color)[#tech_stack.join(" · ")]
  ]

  #let final_summary = if summary != none and summary != "" {
    summary
  } else if description != none and description != "" and (bullets == none or bullets == ()) {
    description
  } else {
    none
  }

  #if final_summary != none [
    #v(2pt)
    #text(size: 9pt, fill: body_color)[#final_summary]
  ]

  #if bullets != none and bullets != () [
    #v(2.5pt)
    #bullet_list(bullets)
  ]
  #v(1.5pt)
]

// 3. RENDER

#header_component(
  resume_data.profile,
  resume_data.at("job_title", default: "Software Engineer"),
)

#let render_section(sec_name) = {
  let name = lower(sec_name)
  if name == "summary" or name == "professional_summary" {
    summary_component(resume_data.at("professional_summary", default: ""))
  } else if name == "skills" or name == "technical_skills" {
    skills_component(resume_data.at("skills", default: none))
  } else if name == "experience" or name == "work_experience" {
    if resume_data.at("experience", default: ()) != () [
      #section_title("Work Experience")
      #for job in resume_data.experience [
        #work_item(
          job.role,
          job.company,
          job.location,
          job.date,
          job.summary,
          job.bullets,
        )
      ]
    ]
  } else if name == "projects" {
    if resume_data.at("projects", default: ()) != () [
      #section_title("Projects")
      #for proj in resume_data.projects [
        #project_item(
          proj.title,
          proj.at("tech_stack", default: ()),
          proj.at("bullets", default: ()),
          url: proj.at("url", default: none),
          summary: proj.at("summary", default: none),
          description: proj.at("description", default: none),
        )
      ]
    ]
  } else if name == "education" {
    if resume_data.at("education", default: ()) != () [
      #section_title("Education")
      #for edu in resume_data.education [
        #edu_item(edu.degree, edu.school, edu.status)
      ]
    ]
  } else if name == "pagebreak" {
    pagebreak()
  }
}

#let default_section_order = ("summary", "skills", "experience", "projects", "education")
#let active_sections = resume_data.at("section_order", default: default_section_order)

#for sec in active_sections [
  #render_section(sec)
]
