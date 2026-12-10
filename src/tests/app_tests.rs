use crate::app::{App, CurrentScreen};
use crate::models::types::{Education, Experience, Profile, Project, JobTitle};
use crossterm::event::KeyCode;

#[test]
fn test_screen_transitions_with_empty_data() {
    let mut app = App::default();

    assert_eq!(app.current_screen, CurrentScreen::Welcome);

    app.handle_key_event(KeyCode::Enter);
    assert_eq!(app.current_screen, CurrentScreen::ProfileView);

    app.handle_key_event(KeyCode::Enter);
    assert_eq!(app.current_screen, CurrentScreen::EducationSelection);

    app.handle_key_event(KeyCode::Enter);
    assert_eq!(app.current_screen, CurrentScreen::ExperienceSelection);
    // With empty data, 'e' should not transition to Bullet Selection
    app.handle_key_event(KeyCode::Char('e'));
    assert_eq!(app.current_screen, CurrentScreen::ExperienceSelection);

    app.handle_key_event(KeyCode::Enter);
    assert_eq!(app.current_screen, CurrentScreen::ProjectsSelection);

    app.handle_key_event(KeyCode::Backspace);
    assert_eq!(app.current_screen, CurrentScreen::ExperienceSelection);

    app.handle_key_event(KeyCode::Backspace);
    assert_eq!(app.current_screen, CurrentScreen::EducationSelection);
}

#[test]
fn test_welcome_to_job_title_transition() {
    let mut app = App::default();
    app.data.job_titles.push(crate::models::types::JobTitle {
        title: "Developer".to_string(),
        professional_summary: "Developer summary".to_string(),
        skills: None,
    });
    app.job_title_list_state.select(Some(0));

    assert_eq!(app.current_screen, CurrentScreen::Welcome);

    app.handle_key_event(KeyCode::Enter);
    assert_eq!(app.current_screen, CurrentScreen::JobTitleSelection);

    app.handle_key_event(KeyCode::Enter);
    assert_eq!(app.current_screen, CurrentScreen::ProfileView);
    assert_eq!(app.data.job_title, Some("Developer".to_string()));
    assert_eq!(app.data.professional_summary, Some("Developer summary".to_string()));
}

fn create_mock_app() -> App {
    let mut app = App::default();
    let mut skills_map = std::collections::BTreeMap::new();
    skills_map.insert("Languages".to_string(), vec!["Rust".to_string(), "TypeScript".to_string()]);

    app.data.job_titles.push(JobTitle {
        title: "Software Engineer".to_string(),
        professional_summary: "Summary".to_string(),
        skills: Some(skills_map),
    });
    app.data.job_titles.push(JobTitle {
        title: "Senior Software Engineer".to_string(),
        professional_summary: "Senior Summary".to_string(),
        skills: None,
    });

    app.data.profile = Some(Profile {
        name: "Test User".to_string(),
        email: "test@example.com".to_string(),
        phone: "1234567890".to_string(),
        url: "github.com/test".to_string(),
        website: "test.com".to_string(),
        location: "Test City".to_string(),
        citizenship: "Test Citizenship".to_string(),
        show_email: true,
        show_phone: true,
    });

    app.data.education.push(Education {
        school: "Test Uni".to_string(),
        degree: "BS".to_string(),
        status: "Graduated".to_string(),
        is_visible: true,
    });
    app.data.education.push(Education {
        school: "Test Uni 2".to_string(),
        degree: "MS".to_string(),
        status: "Graduated".to_string(),
        is_visible: true,
    });

    app.data.experience.push(Experience {
        role: "Dev".to_string(),
        company: "Corp".to_string(),
        location: "City".to_string(),
        date: "2020-2021".to_string(),
        summary: "Did stuff".to_string(),
        bullets: vec!["Bullet 1".to_string(), "Bullet 2".to_string()],
        is_visible: true,
        hidden_bullets: vec![],
    });

    app.data.projects.push(Project {
        title: "Project 1".to_string(),
        url: Some("github.com/example/proj1".to_string()),
        summary: None,
        description: None,
        tech_stack: vec!["Rust".to_string()],
        bullets: vec!["Engineered core parser".to_string(), "Reduced memory usage".to_string()],
        is_visible: true,
        hidden_bullets: vec![],
    });

    app
}

#[test]
fn test_profile_view_toggles() {
    let mut app = create_mock_app();
    app.current_screen = CurrentScreen::ProfileView;

    // Email toggle
    assert!(app.data.profile.as_ref().unwrap().show_email);
    app.handle_key_event(KeyCode::Char('e'));
    assert!(!app.data.profile.as_ref().unwrap().show_email);

    // Phone toggle
    assert!(app.data.profile.as_ref().unwrap().show_phone);
    app.handle_key_event(KeyCode::Char('p'));
    assert!(!app.data.profile.as_ref().unwrap().show_phone);
}

#[test]
fn test_list_navigation_and_toggles() {
    let mut app = create_mock_app();
    
    // Education Selection
    app.current_screen = CurrentScreen::EducationSelection;
    app.education_list_state.select(Some(0));
    
    app.handle_key_event(KeyCode::Char('j'));
    assert_eq!(app.education_list_state.selected(), Some(1));
    app.handle_key_event(KeyCode::Char('k'));
    assert_eq!(app.education_list_state.selected(), Some(0));
    
    // Toggle visibility
    assert!(app.data.education[0].is_visible);
    app.handle_key_event(KeyCode::Char(' '));
    assert!(!app.data.education[0].is_visible);
    
    // Job Title Selection
    app.current_screen = CurrentScreen::JobTitleSelection;
    app.job_title_list_state.select(Some(0));
    
    app.handle_key_event(KeyCode::Down);
    assert_eq!(app.job_title_list_state.selected(), Some(1));
    app.handle_key_event(KeyCode::Up);
    assert_eq!(app.job_title_list_state.selected(), Some(0));

    // Experience Selection
    app.current_screen = CurrentScreen::ExperienceSelection;
    app.experience_list_state.select(Some(0));
    assert!(app.data.experience[0].is_visible);
    app.handle_key_event(KeyCode::Char(' '));
    assert!(!app.data.experience[0].is_visible);
    
    // Projects Selection
    app.current_screen = CurrentScreen::ProjectsSelection;
    app.projects_list_state.select(Some(0));
    assert!(app.data.projects[0].is_visible);
    app.handle_key_event(KeyCode::Char(' '));
    assert!(!app.data.projects[0].is_visible);
}

#[test]
fn test_experience_bullets_navigation() {
    let mut app = create_mock_app();
    app.current_screen = CurrentScreen::ExperienceSelection;
    app.experience_list_state.select(Some(0));
    
    // Go into bullets
    app.handle_key_event(KeyCode::Right);
    assert_eq!(app.current_screen, CurrentScreen::ExperienceBulletSelection);
    assert_eq!(app.experience_bullet_list_state.selected(), Some(0));
    
    // Toggle bullet visibility
    assert!(app.data.experience[0].hidden_bullets.is_empty());
    app.handle_key_event(KeyCode::Char(' '));
    assert!(app.data.experience[0].hidden_bullets.contains(&0));
    
    // Move to next bullet
    app.handle_key_event(KeyCode::Char('j'));
    assert_eq!(app.experience_bullet_list_state.selected(), Some(1));
    
    // Go back via Left
    app.handle_key_event(KeyCode::Left);
    assert_eq!(app.current_screen, CurrentScreen::ExperienceSelection);
}

#[test]
fn test_backward_navigation_preserves_state() {
    let mut app = create_mock_app();
    app.current_screen = CurrentScreen::ProfileView;
    
    // Turn off email
    app.handle_key_event(KeyCode::Char('e'));
    assert!(!app.data.profile.as_ref().unwrap().show_email);
    
    // Move to Education
    app.handle_key_event(KeyCode::Enter);
    assert_eq!(app.current_screen, CurrentScreen::EducationSelection);
    
    // Move back to Profile
    app.handle_key_event(KeyCode::Backspace);
    assert_eq!(app.current_screen, CurrentScreen::ProfileView);
    
    // State should be preserved
    assert!(!app.data.profile.as_ref().unwrap().show_email);

    // Move back to Job Title
    app.handle_key_event(KeyCode::Backspace);
    assert_eq!(app.current_screen, CurrentScreen::JobTitleSelection);
}

#[test]
fn test_quit_from_screens() {
    let mut app = create_mock_app();
    
    let screens_to_test = vec![
        CurrentScreen::Welcome,
        CurrentScreen::JobTitleSelection,
        CurrentScreen::ProfileView,
        CurrentScreen::EducationSelection,
        CurrentScreen::ExperienceSelection,
        CurrentScreen::ExperienceBulletSelection,
        CurrentScreen::ProjectsSelection,
        CurrentScreen::Success("dummy.pdf".to_string()),
        CurrentScreen::Error("dummy error".to_string()),
    ];

    for screen in screens_to_test {
        app.current_screen = screen;
        app.handle_key_event(KeyCode::Char('q'));
        assert_eq!(app.current_screen, CurrentScreen::Exiting);
    }
}

#[test]
fn test_backspace_from_all_screens() {
    let mut app = create_mock_app();

    // ProjectsSelection -> ExperienceSelection
    app.current_screen = CurrentScreen::ProjectsSelection;
    app.handle_key_event(KeyCode::Backspace);
    assert_eq!(app.current_screen, CurrentScreen::ExperienceSelection);

    // ExperienceBulletSelection -> ExperienceSelection
    app.current_screen = CurrentScreen::ExperienceBulletSelection;
    app.handle_key_event(KeyCode::Backspace);
    assert_eq!(app.current_screen, CurrentScreen::ExperienceSelection);

    // ExperienceSelection -> EducationSelection
    app.current_screen = CurrentScreen::ExperienceSelection;
    app.handle_key_event(KeyCode::Backspace);
    assert_eq!(app.current_screen, CurrentScreen::EducationSelection);

    // EducationSelection -> ProfileView
    app.current_screen = CurrentScreen::EducationSelection;
    app.handle_key_event(KeyCode::Backspace);
    assert_eq!(app.current_screen, CurrentScreen::ProfileView);

    // ProfileView -> JobTitleSelection (since we have job titles)
    app.current_screen = CurrentScreen::ProfileView;
    app.handle_key_event(KeyCode::Backspace);
    assert_eq!(app.current_screen, CurrentScreen::JobTitleSelection);

    // JobTitleSelection -> Welcome
    app.current_screen = CurrentScreen::JobTitleSelection;
    app.handle_key_event(KeyCode::Backspace);
    assert_eq!(app.current_screen, CurrentScreen::Welcome);

    // ProfileView -> Welcome (if job titles empty)
    app.data.job_titles.clear();
    app.current_screen = CurrentScreen::ProfileView;
    app.handle_key_event(KeyCode::Backspace);
    assert_eq!(app.current_screen, CurrentScreen::Welcome);
}

#[test]
fn test_list_wrapping_behavior() {
    let mut app = create_mock_app();
    
    // Education Selection Wrap Around
    app.current_screen = CurrentScreen::EducationSelection;
    app.education_list_state.select(Some(1)); // Last item (since mock has 2)
    
    // Move next (wrap to 0)
    app.handle_key_event(KeyCode::Char('j'));
    assert_eq!(app.education_list_state.selected(), Some(0));
    
    // Move previous (wrap to 1)
    app.handle_key_event(KeyCode::Char('k'));
    assert_eq!(app.education_list_state.selected(), Some(1));
}

#[test]
fn test_empty_list_navigation() {
    let mut app = App::default(); // all lists are empty
    
    // Empty Education
    app.current_screen = CurrentScreen::EducationSelection;
    app.handle_key_event(KeyCode::Char('j'));
    assert_eq!(app.education_list_state.selected(), None);
    app.handle_key_event(KeyCode::Char('k'));
    assert_eq!(app.education_list_state.selected(), None);
    
    // Space should not panic
    app.handle_key_event(KeyCode::Char(' '));
    assert_eq!(app.education_list_state.selected(), None);

    // Empty Experience Bullets Transition Should Not Occur
    app.current_screen = CurrentScreen::ExperienceSelection;
    app.handle_key_event(KeyCode::Char('e'));
    assert_eq!(app.current_screen, CurrentScreen::ExperienceSelection); // Shouldn't transition
    
    // Test transitioning fails if experience has NO bullets
    app.data.experience.push(crate::models::types::Experience {
        role: "Dev".to_string(),
        company: "Corp".to_string(),
        location: "City".to_string(),
        date: "2020".to_string(),
        summary: "Sum".to_string(),
        bullets: vec![], // Empty bullets
        is_visible: true,
        hidden_bullets: vec![],
    });
    app.experience_list_state.select(Some(0));
    app.handle_key_event(KeyCode::Right);
    assert_eq!(app.current_screen, CurrentScreen::ExperienceSelection); // Shouldn't transition
}

#[test]
fn test_terminal_screens_exit_keys() {
    let mut app = create_mock_app();
    
    let exit_keys = vec![KeyCode::Char('q'), KeyCode::Enter, KeyCode::Esc];

    for &key in &exit_keys {
        app.current_screen = CurrentScreen::Success("dummy.pdf".to_string());
        app.handle_key_event(key);
        assert_eq!(app.current_screen, CurrentScreen::Exiting);

        app.current_screen = CurrentScreen::Error("dummy error".to_string());
        app.handle_key_event(key);
        assert_eq!(app.current_screen, CurrentScreen::Exiting);
    }
}

#[test]
fn test_unmapped_keys_ignored() {
    let mut app = create_mock_app();
    app.current_screen = CurrentScreen::Welcome;

    app.handle_key_event(KeyCode::Char('z'));
    assert_eq!(app.current_screen, CurrentScreen::Welcome);
}

#[test]
fn test_skills_propagation() {
    let mut app = create_mock_app();
    app.data.job_title = Some("Software Engineer".to_string());
    let filtered = app.data.to_filtered_data();

    assert!(filtered.skills.contains_key("Languages"));
    assert_eq!(filtered.skills.get("Languages").unwrap(), &vec!["Rust".to_string(), "TypeScript".to_string()]);
}

#[test]
fn test_preset_custom_skills_override() {
    let mut app = create_mock_app();
    let mut custom_skills = std::collections::BTreeMap::new();
    custom_skills.insert(
        "AI & Security".to_string(),
        vec!["QLoRA".to_string(), "InjecAgent".to_string()],
    );

    let preset = crate::models::SelectionPreset {
        job_title: Some("Software Engineer".to_string()),
        skills: Some(custom_skills),
        ..Default::default()
    };

    app.data.apply_preset(&preset);
    let filtered = app.data.to_filtered_data();

    assert!(filtered.skills.contains_key("AI & Security"));
    assert_eq!(
        filtered.skills.get("AI & Security").unwrap(),
        &vec!["QLoRA".to_string(), "InjecAgent".to_string()]
    );
    assert!(!filtered.skills.contains_key("Languages"));
}

#[test]
fn test_pdf_generation() {
    let mut app = create_mock_app();
    app.data.job_title = Some("Software Engineer".to_string());
    let pdf_path = crate::pdf::generate_pdf(&app.data);
    assert!(pdf_path.is_ok(), "PDF generation failed: {:?}", pdf_path.err());
}

#[test]
fn test_preset_application_and_validation() {
    let mut app = create_mock_app();
    let preset = crate::models::SelectionPreset {
        job_title: Some("Software Engineer".to_string()),
        professional_summary: Some("Tailored summary test".to_string()),
        skills: None,
        projects: Some(vec![crate::models::ProjectFilterItem::Simple(
            "Project 1".to_string(),
        )]),
        education: Some(vec!["Test Uni".to_string()]),
        experience: Some(vec![crate::models::ExperienceFilter {
            company: "Corp".to_string(),
            bullets: Some(vec!["Bullet 1".to_string()]),
        }]),
        profile: Some(crate::models::ProfileFilter {
            show_email: Some(false),
            show_phone: Some(true),
        }),
        ..Default::default()
    };

    let report = app.data.apply_preset(&preset);

    assert_eq!(report.matched_job_title, Some("Software Engineer".to_string()));
    assert_eq!(app.data.professional_summary, Some("Tailored summary test".to_string()));
    assert_eq!(report.matched_projects, vec!["Project 1".to_string()]);
    assert_eq!(report.matched_bullets, 1);
    assert_eq!(app.data.profile.as_ref().unwrap().show_email, false);
}

#[test]
fn test_project_detailed_preset_matching() {
    let mut app = create_mock_app();
    let preset = crate::models::SelectionPreset {
        projects: Some(vec![crate::models::ProjectFilterItem::Detailed {
            title: "Project 1".to_string(),
            bullets: Some(vec!["Reduced memory usage".to_string()]),
        }]),
        ..Default::default()
    };

    let report = app.data.apply_preset(&preset);

    assert_eq!(report.matched_projects, vec!["Project 1".to_string()]);
    assert_eq!(report.matched_project_bullets, 1);
    assert_eq!(report.total_project_bullets_requested, 1);
    assert_eq!(app.data.projects[0].hidden_bullets, vec![0]); // Bullet 0 "Engineered core parser" hidden
}

#[test]
fn test_project_bullet_toggles() {
    let mut app = create_mock_app();
    app.current_screen = CurrentScreen::ProjectsSelection;
    app.projects_list_state.select(Some(0));

    // Press 'e' to enter bullet selection
    app.handle_key_event(KeyCode::Char('e'));
    assert_eq!(app.current_screen, CurrentScreen::ProjectBulletSelection);
    assert_eq!(app.project_bullet_list_state.selected(), Some(0));

    // Toggle first bullet
    assert!(!app.data.projects[0].hidden_bullets.contains(&0));
    app.handle_key_event(KeyCode::Char(' '));
    assert!(app.data.projects[0].hidden_bullets.contains(&0));

    // Return back to ProjectsSelection
    app.handle_key_event(KeyCode::Enter);
    assert_eq!(app.current_screen, CurrentScreen::ProjectsSelection);
}

#[test]
fn test_preset_dump_schema() {
    let schema = crate::cli::dump_preset_schema();
    assert!(schema.contains("job_title:"));
    assert!(schema.contains("experience:"));
    assert!(schema.contains("projects:"));
}

#[test]
fn test_unmatched_diagnostics_and_json_report() {
    let mut app = create_mock_app();
    let preset = crate::models::SelectionPreset {
        job_title: Some("Nonexistent Title".to_string()),
        projects: Some(vec![crate::models::ProjectFilterItem::Simple(
            "Nonexistent Project".to_string(),
        )]),
        education: Some(vec!["Nonexistent School".to_string()]),
        experience: Some(vec![crate::models::ExperienceFilter {
            company: "FooBar Baz Inc".to_string(),
            bullets: Some(vec!["Nonexistent Bullet".to_string()]),
        }]),
        ..Default::default()
    };

    let report = app.data.apply_preset(&preset);

    assert!(report.has_unmatched());
    assert_eq!(report.unmatched_job_title, Some("Nonexistent Title".to_string()));
    assert_eq!(report.unmatched_projects, vec!["Nonexistent Project".to_string()]);
    assert_eq!(report.unmatched_education, vec!["Nonexistent School".to_string()]);
    assert_eq!(report.unmatched_companies, vec!["FooBar Baz Inc".to_string()]);
    assert_eq!(
        report.unmatched_bullets,
        vec![crate::models::preset::UnmatchedBullet {
            company: "FooBar Baz Inc".to_string(),
            query: "Nonexistent Bullet".to_string(),
        }]
    );

    let json_val = report.to_json_value("failed", None);
    assert_eq!(json_val["status"], "failed");
    assert_eq!(json_val["validation"]["job_title"]["matched"], false);
    assert_eq!(json_val["validation"]["projects"]["missing"][0], "Nonexistent Project");
}

#[test]
fn test_data_item_listing() {
    let app = create_mock_app();
    let text = app.data.list_items_text();
    assert!(text.contains("=== SELECTABLE JOB TITLES ==="));
    assert!(text.contains("Software Engineer"));
    assert!(text.contains("=== SELECTABLE PROJECTS & BULLETS ==="));
    assert!(text.contains("Project 1"));
    assert!(text.contains("Engineered core parser"));

    let json = app.data.list_items_json();
    assert_eq!(json["status"], "success");
    assert_eq!(json["job_titles"][0]["title"], "Software Engineer");
    assert_eq!(json["projects"][0]["title"], "Project 1");
    assert_eq!(json["projects"][0]["bullets"][0], "Engineered core parser");
}

#[test]
fn test_custom_export_path() {
    let mut app = create_mock_app();
    app.data.job_title = Some("Software Engineer".to_string());

    let custom_target = "data/output/test_custom_cv.pdf";
    let pdf_path = crate::pdf::generate_pdf_with_export(&app.data, Some(custom_target));
    assert!(pdf_path.is_ok(), "Custom PDF export failed: {:?}", pdf_path.err());
    assert_eq!(pdf_path.unwrap(), custom_target);
    assert!(std::path::Path::new(custom_target).exists());

    // Cleanup
    let _ = std::fs::remove_file(custom_target);
}

#[test]
fn test_preset_schema_includes_cover_letter() {
    let schema = crate::cli::dump_preset_schema();
    assert!(schema.contains("cover_letter:"));
    assert!(schema.contains("company:"));
    assert!(schema.contains("paragraphs:"));
}

#[test]
fn test_cover_letter_preset_application_and_export() {
    let mut app = create_mock_app();
    let preset = crate::models::SelectionPreset {
        job_title: Some("Software Engineer".to_string()),
        cover_letter: Some(crate::models::types::CoverLetterPreset {
            company: "Acme Corp".to_string(),
            recipient: Some("Engineering Hiring Team".to_string()),
            date: Some("auto".to_string()),
            address: Some(vec!["San Francisco, CA".to_string()]),
            subject: Some("Application for Software Engineer".to_string()),
            paragraphs: vec![
                "I am excited to apply for the Software Engineer role.".to_string(),
                "At my previous job, I solved latency bottlenecks with Redis.".to_string(),
            ],
            sign_off: Some("Best regards,".to_string()),
        }),
        ..Default::default()
    };

    let report = app.data.apply_preset(&preset);
    assert_eq!(report.cover_letter_company, Some("Acme Corp".to_string()));
    assert!(app.data.cover_letter.is_some());

    let cl = app.data.cover_letter.as_ref().unwrap();
    let export_result = crate::pdf::generate_cover_letter_pdf(&app.data, cl, Some("data/output/test_cover_letter.pdf"));
    assert!(export_result.is_ok(), "Cover letter generation failed: {:?}", export_result.err());

    let output_file = export_result.unwrap();
    assert!(std::path::Path::new(&output_file).exists());

    // Cleanup
    let _ = std::fs::remove_file(&output_file);
}

#[test]
fn test_company_in_resume_filename() {
    let mut app = create_mock_app();
    app.data.job_title = Some("Fullstack Engineer".to_string());
    app.data.target_company = Some("CloudScale Systems".to_string());

    // Generate PDF to data/output/ (no custom export path override)
    let pdf_path = crate::pdf::generate_pdf_with_export(&app.data, None);
    assert!(pdf_path.is_ok(), "PDF generation failed: {:?}", pdf_path.err());
    let path_str = pdf_path.unwrap();

    assert!(path_str.contains("CloudScale Systems"));
    assert!(path_str.contains("Test User - CloudScale Systems - Fullstack Engineer"));
    assert!(std::path::Path::new(&path_str).exists());

    // Cleanup
    let _ = std::fs::remove_file(&path_str);
}

#[test]
fn test_preset_project_order_preserved() {
    let mut app = create_mock_app();
    app.data.projects.push(crate::models::types::Project {
        title: "Project 2".to_string(),
        url: None,
        summary: None,
        description: None,
        tech_stack: vec!["Python".to_string()],
        bullets: vec!["Deployed microservice".to_string()],
        is_visible: true,
        hidden_bullets: vec![],
    });

    // Mock app now has Project 1 at index 0, Project 2 at index 1
    assert_eq!(app.data.projects[0].title, "Project 1");
    assert_eq!(app.data.projects[1].title, "Project 2");

    let preset = crate::models::SelectionPreset {
        projects: Some(vec![
            crate::models::ProjectFilterItem::Simple("Project 2".to_string()),
            crate::models::ProjectFilterItem::Simple("Project 1".to_string()),
        ]),
        ..Default::default()
    };

    let report = app.data.apply_preset(&preset);
    assert_eq!(report.matched_projects.len(), 2);

    let filtered = app.data.to_filtered_data();
    assert_eq!(filtered.projects.len(), 2);
    // Project 2 should now come FIRST because it was listed first in the preset
    assert_eq!(filtered.projects[0].title, "Project 2");
    assert_eq!(filtered.projects[1].title, "Project 1");
}

#[test]
fn test_preset_education_order_preserved() {
    let mut app = create_mock_app();
    assert_eq!(app.data.education[0].school, "Test Uni");
    assert_eq!(app.data.education[1].school, "Test Uni 2");

    let preset = crate::models::SelectionPreset {
        education: Some(vec!["Test Uni 2".to_string(), "Test Uni".to_string()]),
        ..Default::default()
    };

    let report = app.data.apply_preset(&preset);
    assert_eq!(report.matched_education.len(), 2);

    let filtered = app.data.to_filtered_data();
    assert_eq!(filtered.education.len(), 2);
    // Test Uni 2 should now come FIRST
    assert_eq!(filtered.education[0].school, "Test Uni 2");
    assert_eq!(filtered.education[1].school, "Test Uni");
}

#[test]
fn test_layout_telemetry_and_page_budget_enforcement() {
    let mut app = create_mock_app();
    app.data.job_title = Some("Software Engineer".to_string());

    // Test inspect_layout directly
    let telemetry_res = crate::pdf::inspect_layout(&app.data, Some(10));
    assert!(telemetry_res.is_ok(), "Layout inspection failed: {:?}", telemetry_res.err());
    let telemetry = telemetry_res.unwrap();
    assert!(telemetry.resume_pages >= 1);
    assert_eq!(telemetry.max_resume_pages, Some(10));
    assert!(!telemetry.resume_overflow);

    // Test overflow detection with max_pages: 0
    let overflow_res = crate::pdf::inspect_layout(&app.data, Some(0));
    assert!(overflow_res.is_ok());
    let overflow_telemetry = overflow_res.unwrap();
    assert!(overflow_telemetry.resume_overflow);
    assert!(overflow_telemetry.has_overflow());

    // Test integration into ValidationReport
    let mut report = crate::models::ValidationReport::default();
    report.layout_telemetry = Some(overflow_telemetry);
    assert!(report.has_unmatched()); // Layout overflow should trigger failure
}

#[test]
fn test_layout_section_ordering_and_pagebreak() {
    let mut app = create_mock_app();
    let preset = crate::models::SelectionPreset {
        layout: Some(crate::models::types::LayoutConfig {
            section_order: Some(vec![
                "skills".to_string(),
                "pagebreak".to_string(),
                "projects".to_string(),
                "education".to_string(),
            ]),
            ..Default::default()
        }),
        ..Default::default()
    };

    app.data.apply_preset(&preset);
    let filtered = app.data.to_filtered_data();
    assert!(filtered.section_order.is_some());
    let order = filtered.section_order.as_ref().unwrap();
    assert_eq!(order, &vec!["skills", "pagebreak", "projects", "education"]);

    // Test conversion to Typst Dict
    use typst::foundations::Dict;
    let dict: Dict = filtered.into();
    assert!(dict.get("section_order").is_ok());
}

#[test]
fn test_preset_schema_includes_company_layout_and_notes() {
    let schema = crate::cli::dump_preset_schema();
    assert!(schema.contains("target_company:"));
    assert!(schema.contains("layout:"));
    assert!(schema.contains("section_order:"));
    assert!(schema.contains("max_pages:"));
    assert!(schema.contains("NOTE on Project Ordering & Content:"));
}

#[test]
fn test_experience_preset_hides_unlisted_companies() {
    let mut app = create_mock_app();
    app.data.experience.push(Experience {
        role: "Backend Engineer".to_string(),
        company: "BetaSystems".to_string(),
        location: "Remote".to_string(),
        date: "2022-2024".to_string(),
        summary: "Built APIs".to_string(),
        bullets: vec!["Handled queues".to_string()],
        is_visible: true,
        hidden_bullets: vec![],
    });

    // When experience is omitted from preset, all entries remain visible
    let empty_exp_preset = crate::models::SelectionPreset::default();
    app.data.apply_preset(&empty_exp_preset);
    assert_eq!(app.data.to_filtered_data().experience.len(), 2);

    // When experience lists only "Corp", "BetaSystems" is hidden
    let filtered_exp_preset = crate::models::SelectionPreset {
        experience: Some(vec![crate::models::ExperienceFilter {
            company: "Corp".to_string(),
            bullets: Some(vec!["Bullet 1".to_string()]),
        }]),
        ..Default::default()
    };
    app.data.apply_preset(&filtered_exp_preset);
    let filtered = app.data.to_filtered_data();
    assert_eq!(filtered.experience.len(), 1);
    assert_eq!(filtered.experience[0].company, "Corp");
    assert_eq!(filtered.experience[0].bullets, vec!["Bullet 1".to_string()]);
}

#[test]
fn test_lint_clean_preset_passes() {
    let mut app = create_mock_app();
    let para1 = std::iter::repeat("word").take(110).collect::<Vec<_>>().join(" ");
    let para2 = std::iter::repeat("code").take(110).collect::<Vec<_>>().join(" ");

    let preset = crate::models::SelectionPreset {
        target_company: Some("Acme Corp".to_string()),
        job_title: Some("Software Engineer".to_string()),
        professional_summary: Some("Systems engineer focused on reliable Rust services.".to_string()),
        cover_letter: Some(crate::models::types::CoverLetterPreset {
            company: "Acme Corp".to_string(),
            recipient: Some("Platform Engineering Team".to_string()),
            date: Some("10 December 2026".to_string()),
            address: None,
            subject: Some("Application for Software Engineer".to_string()),
            paragraphs: vec![para1, para2],
            sign_off: Some("Sincerely,".to_string()),
        }),
        ..Default::default()
    };

    let mut report = app.data.apply_preset(&preset);
    let lint_report = app.data.lint(Some(&preset));
    assert!(!lint_report.has_issues(), "Unexpected lint issues: {:?}", lint_report.issues);
    assert_eq!(lint_report.cover_letter_word_count, Some(220));

    report.lint_report = Some(lint_report);
    assert!(!report.has_unmatched());

    let json_val = report.to_json_value("success", None);
    assert_eq!(json_val["validation"]["lint"]["status"], "ok");
    assert_eq!(json_val["validation"]["lint"]["cover_letter_word_count"], 220);
    assert_eq!(json_val["validation"]["lint"]["issue_count"], 0);
}

#[test]
fn test_lint_detects_all_prose_and_metadata_issues() {
    let mut app = create_mock_app();
    let preset = crate::models::SelectionPreset {
        target_company: Some("Acme Corp".to_string()),
        job_title: Some("Software Engineer".to_string()),
        professional_summary: Some("Systems engineer—leveraging Rust.".to_string()),
        cover_letter: Some(crate::models::types::CoverLetterPreset {
            company: "Different Corp".to_string(),
            recipient: Some("Jane Doe, Engineering Manager".to_string()),
            date: Some("auto".to_string()),
            address: None,
            subject: Some("Application".to_string()),
            paragraphs: vec![
                "I am thrilled to seamlessly apply for this role.".to_string(),
            ],
            sign_off: None,
        }),
        ..Default::default()
    };

    let mut report = app.data.apply_preset(&preset);
    let lint_report = app.data.lint(Some(&preset));
    assert!(lint_report.has_issues());

    let codes: Vec<&str> = lint_report.issues.iter().map(|i| i.code.as_str()).collect();
    assert!(codes.contains(&"em_dash"), "Missing em_dash in {:?}", codes);
    assert!(codes.contains(&"banned_cliche"), "Missing banned_cliche in {:?}", codes);
    assert!(codes.contains(&"company_mismatch"), "Missing company_mismatch in {:?}", codes);
    assert!(codes.contains(&"recipient_comma"), "Missing recipient_comma in {:?}", codes);
    assert!(
        codes.contains(&"cover_letter_word_count"),
        "Missing cover_letter_word_count in {:?}",
        codes
    );

    let offending: Vec<&str> = lint_report
        .issues
        .iter()
        .filter_map(|i| i.offending_text.as_deref())
        .collect();
    assert!(offending.contains(&"leveraging"));
    assert!(offending.contains(&"thrilled"));
    assert!(offending.contains(&"seamless"));

    report.lint_report = Some(lint_report);
    assert!(report.has_unmatched());

    let json_val = report.to_json_value("failed", None);
    assert_eq!(json_val["validation"]["lint"]["status"], "failed");
    assert!(json_val["validation"]["lint"]["issue_count"].as_u64().unwrap() >= 6);
}

#[test]
fn test_lint_detects_overlong_cover_letter() {
    let mut app = create_mock_app();
    let long_para = std::iter::repeat("rust").take(265).collect::<Vec<_>>().join(" ");
    let preset = crate::models::SelectionPreset {
        target_company: Some("Acme Corp".to_string()),
        job_title: Some("Software Engineer".to_string()),
        cover_letter: Some(crate::models::types::CoverLetterPreset {
            company: "Acme Corp".to_string(),
            recipient: Some("Hiring Team".to_string()),
            date: Some("auto".to_string()),
            address: None,
            subject: Some("Application".to_string()),
            paragraphs: vec![long_para],
            sign_off: None,
        }),
        ..Default::default()
    };

    app.data.apply_preset(&preset);
    let lint_report = app.data.lint(Some(&preset));
    assert_eq!(lint_report.cover_letter_word_count, Some(265));
    assert!(
        lint_report
            .issues
            .iter()
            .any(|i| i.code == "cover_letter_word_count")
    );
}
