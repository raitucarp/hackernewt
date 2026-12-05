use hn_jobs::{Category, Season, Seniority, TagKind, WorkMode, parse_title};

#[test]
fn jiga_example_from_spec() {
    let job = parse_title("Jiga (YC W21) Is Hiring Staff Product Manager to Make Manufacturing Great Again");
    assert_eq!(job.company.as_deref(), Some("Jiga"));
    let cohort = job.cohort.unwrap();
    assert_eq!((cohort.season, cohort.year), (Season::Winter, 2021));
    assert_eq!(job.roles, vec!["Staff Product Manager"]);
    assert_eq!(job.seniority, Some(Seniority::Staff));
    assert_eq!(job.category, Some(Category::Product));
    assert_eq!(job.tagline.as_deref(), Some("Make Manufacturing Great Again"));
    let labels: Vec<_> = job.tags().into_iter().map(|t| t.label).collect();
    assert!(labels.starts_with(&["YC".into(), "Winter '21".into(), "Jiga".into()]));
}

#[test]
fn remote_parenthetical_and_plural_roles() {
    let job = parse_title("Hightouch (YC S19) is hiring engineers (remote, US/Canada/Europe)");
    assert_eq!(job.roles, vec!["Engineers"]);
    assert_eq!(job.work_mode, Some(WorkMode::Remote));
    assert_eq!(job.location.as_deref(), Some("US/Canada/Europe"));
}

#[test]
fn location_after_in() {
    let job = parse_title("Zeitview (YC S15) Is Hiring a Senior Data Engineer in Los Angeles");
    assert_eq!(job.roles, vec!["Senior Data Engineer"]);
    assert_eq!(job.location.as_deref(), Some("Los Angeles"));
    assert_eq!(job.category, Some(Category::Data));
}

#[test]
fn coordinated_roles() {
    let job = parse_title("Ashby (YC W19) is hiring engineers and designers who love craft");
    assert_eq!(job.roles, vec!["Engineers", "Designers"]);
    assert_eq!(job.tagline.as_deref(), Some("Love craft"));
}

#[test]
fn no_role_just_pitch() {
    let job = parse_title("Mux (YC W16) Is Hiring – Help Us Build Video Infrastructure");
    assert!(job.roles.is_empty());
    assert_eq!(job.tagline.as_deref(), Some("Help Us Build Video Infrastructure"));
}

#[test]
fn role_at_company_with_dash() {
    let job = parse_title("Founding Engineer at Tandem (YC X25) – Remote, US");
    assert_eq!(job.company.as_deref(), Some("Tandem"));
    assert_eq!(job.roles, vec!["Founding Engineer"]);
    assert_eq!(job.seniority, Some(Seniority::Founding));
    assert_eq!(job.cohort.unwrap().season, Season::Spring);
    assert_eq!(job.work_mode, Some(WorkMode::Remote));
}

#[test]
fn non_yc_company() {
    let job = parse_title("Gumroad is hiring a Head of Design");
    assert_eq!(job.company.as_deref(), Some("Gumroad"));
    assert!(job.cohort.is_none());
    assert_eq!(job.roles, vec!["Head of Design"]);
    assert_eq!(job.seniority, Some(Seniority::Head));
    assert!(job.tags().iter().all(|t| t.kind != TagKind::YCombinator));
}

#[test]
fn colon_role_without_verb() {
    let job = parse_title("Tandem Health (YC W24): Senior Backend Engineer");
    assert_eq!(job.company.as_deref(), Some("Tandem Health"));
    assert_eq!(job.roles, vec!["Senior Backend Engineer"]);
}

#[test]
fn unknown_batch_letter_and_role_after_dash() {
    let job = parse_title("Autostep (YC P26) Is Hiring – AI/Software Engineering Contractor");
    assert_eq!(job.company.as_deref(), Some("Autostep"));
    assert_eq!(job.cohort.unwrap().to_string(), "Batch P26");
    assert_eq!(job.roles, vec!["AI/Software Engineering Contractor"]);
}

#[test]
fn role_first_company_last() {
    let job = parse_title("Head of Software Engineering – NOX Metals");
    assert_eq!(job.company.as_deref(), Some("NOX Metals"));
    assert_eq!(job.roles, vec!["Head of Software Engineering"]);
    assert_eq!(job.seniority, Some(Seniority::Head));
}

#[test]
fn comma_list_sharing_one_noun() {
    let job = parse_title("Weave (YC W25) is hiring ML, AI, product, & design engineers");
    assert_eq!(job.roles, vec!["ML, AI, Product, & Design Engineers"]);
    assert!(job.tagline.is_none());
}

#[test]
fn comma_ends_role_otherwise() {
    let job = parse_title("Acme (YC S20) is hiring a Senior Engineer, remote-first");
    assert_eq!(job.roles, vec!["Senior Engineer"]);
    assert_eq!(job.work_mode, Some(WorkMode::Remote));
}
