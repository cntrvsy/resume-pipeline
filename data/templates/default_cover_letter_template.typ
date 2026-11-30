// 1. DATA & CONFIG
#import sys: inputs

// Fallback data for VS Code previewing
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
  cover_letter: (
    company: "Acme Corp",
    recipient: "Engineering Hiring Team",
    date: "30 November 2026",
    address: ("London, UK",),
    subject: "Application for Full-Stack Software Engineer",
    paragraphs: (
      "When I read about Acme Corp's migration to event-driven edge services, it matched the exact work I have been doing in TypeScript, Hono, and Cloudflare Workers.",
      "At CloudScale Systems, I migrated our core booking and payment platform to a decoupled monorepo, introducing signed webhook verification and automated Playwright/Vitest suites.",
      "I would welcome the chance to discuss how my hands-on full-stack background can support your team.",
    ),
    sign_off: "Sincerely,",
  ),
)

#let letter_data = if "cover_letter" in inputs { inputs } else { fallback_data }
#let profile = letter_data.at("profile", default: fallback_data.profile)
#let cl = letter_data.at("cover_letter", default: fallback_data.cover_letter)
#let job_title = letter_data.at("job_title", default: "Software Engineer")

// STYLING DESIGN TOKENS (Shared with default_resume_template.typ)
#let primary_color = rgb("#111827")   // Near-black for headings & signatures
#let accent_color = rgb("#1d4ed8")    // Crisp cobalt blue
#let secondary_color = rgb("#4b5563") // Slate gray for metadata/dates
#let muted_rule = rgb("#d1d5db")      // Subtle divider gray
#let body_color = rgb("#1f2937")      // High-contrast readable body text

#set document(
  title: profile.name + " - Cover Letter - " + cl.at("company", default: ""),
  author: profile.name,
)

#set page(
  paper: "a4",
  margin: (x: 0.65in, top: 0.58in, bottom: 0.58in),
)

// Note: Embedded font family is Liberation Sans (Regular, Bold, Italic, BoldItalic only)
#set text(
  font: "Liberation Sans",
  lang: "en",
  size: 10pt,
  fill: body_color,
  weight: "regular",
)

#set par(leading: 0.58em, justify: false)

// 2. HEADER COMPONENT (Two-line layout matching Resume Header)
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
  v(6pt)
  line(length: 100%, stroke: 0.6pt + muted_rule)
  v(10pt)
}

#header_component(profile, job_title)

// 3. RECIPIENT & METADATA SECTION
#grid(
  columns: (1fr, auto),
  [
    #if cl.at("recipient", default: "") != "" [
      #text(weight: "bold", fill: primary_color)[#cl.recipient] \
    ]
    #if cl.at("company", default: "") != "" [
      #text(weight: "bold", fill: body_color)[#cl.company] \
    ]
    #if cl.at("address", default: ()) != () [
      #for line in cl.address [
        #text(fill: secondary_color, size: 9.5pt)[#line] \
      ]
    ]
  ],
  [
    #align(right)[
      #text(fill: secondary_color, size: 9.5pt)[#cl.at("date", default: "")]
    ]
  ],
)

#v(12pt)

// 4. SUBJECT LINE
#let subject_text = cl.at("subject", default: "")
#if subject_text != "" [
  #text(weight: "bold", size: 10.5pt, fill: primary_color)[#subject_text]
  #v(8pt)
] else if job_title != "" and job_title != "N/A" [
  #text(weight: "bold", size: 10.5pt, fill: primary_color)[Re: Application for #job_title]
  #v(8pt)
]

// 5. SALUTATION
#let recipient_name = cl.at("recipient", default: "Hiring Team")
#text(fill: body_color)[Dear #recipient_name,]

#v(8pt)

// 6. BODY PARAGRAPHS
#let paragraphs = cl.at("paragraphs", default: ())
#for (i, p) in paragraphs.enumerate() [
  #p
  #if i < paragraphs.len() - 1 [
    #v(9pt)
  ]
]

#v(14pt)

// 7. SIGN-OFF & SIGNATURE
#let sign_off_text = cl.at("sign_off", default: "Sincerely,")
#text(fill: body_color)[#sign_off_text]

#v(16pt)
#text(weight: "bold", size: 10.5pt, fill: primary_color)[#profile.name]
