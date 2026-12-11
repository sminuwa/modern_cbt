mod bulk_demo;

use laravel::db::seeder;
use laravel::model::create;

use crate::models::{
    AcademicLevel, AcademicSession, Candidate, College, CollegeUser, CollegeUserRole, Course,
    Department, Faculty, Permission, Programme, QuestionBank, QuestionTopic, Registration, Role,
    Semester, User,
};
use crate::support::centre_service;
use crate::support::permissions::{self, ALL};
use crate::support::question_service::{self, OptionInput, QuestionInput};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    // Permissions
    for def in permissions::definitions() {
        create!(Permission {
            id: laravel::str::uuid7(),
            name: def.name.to_string(),
            slug: def.slug.to_string(),
            group: Some(def.group.to_string()),
        })
        .await?;
    }

    let permission_rows = Permission::query().get().await?;
    let slug_to_id: std::collections::HashMap<_, _> = permission_rows
        .iter()
        .map(|p| (p.slug.clone(), p.id))
        .collect();

    let role_specs: &[(&str, &str, &[&str])] = &[
        ("college-admin", "College Administrator", ALL),
        (
            "registrar",
            "Registrar",
            &[
                "users.manage",
                "academic.manage",
                "candidates.manage",
                "results.view",
                "results.approve",
                "exams.approve",
                "exams.publish",
            ],
        ),
        (
            "hod",
            "Head of Department",
            &[
                "academic.manage",
                "candidates.manage",
                "questions.create",
                "questions.review",
                "exams.create",
                "exams.edit",
                "exams.submit",
                "exams.review",
                "results.view",
            ],
        ),
        (
            "examination-officer",
            "Examination Officer",
            &[
                "candidates.manage",
                "exams.create",
                "exams.edit",
                "exams.submit",
                "exams.review",
                "centres.manage",
                "results.view",
            ],
        ),
        (
            "lecturer",
            "Lecturer",
            &[
                "questions.create",
                "exams.create",
                "exams.edit",
                "exams.submit",
                "results.view",
            ],
        ),
    ];

    let mut college_admin_role_id = None;
    let mut lecturer_role_id = None;
    for (slug, name, perms) in role_specs {
        let role = create!(Role {
            id: laravel::str::uuid7(),
            college_id: None::<laravel::str::Uuid>,
            name: (*name).to_string(),
            slug: (*slug).to_string(),
            is_system: true,
        })
        .await?;

        if *slug == "college-admin" {
            college_admin_role_id = Some(role.id);
        }
        if *slug == "lecturer" {
            lecturer_role_id = Some(role.id);
        }

        for perm_slug in *perms {
            if let Some(permission_id) = slug_to_id.get(*perm_slug) {
                role.permissions().attach(*permission_id).await?;
            }
        }
    }

    let admin = create!(User::factory().platform_admin() {
        uuid: laravel::str::uuid7(),
        name: "Platform Admin",
        email: "admin@cbt.local",
        password: "password",
        status: "active",
    })
    .await?;

    let college = create!(College::factory() {
        id: laravel::str::uuid7(),
        code: "FCT",
        name: "FCT College of Education",
        slug: "fct",
        status: "active",
        short_name: Some("FCT"),
        settings: Some(laravel::db::Json(serde_json::json!({"exam_workflow": {"mode": "approval"}}))),
    })
    .await?;

    // Platform admin stays platform-scoped; college staff are seeded separately.

    // FCT academic demo (Phase 05 / M2)
    let faculty = create!(Faculty {
        id: laravel::str::uuid7(),
        college_id: college.id,
        name: "School of Engineering & Technology".to_string(),
        status: "active".to_string(),
    })
    .await?;

    let department = create!(Department {
        id: laravel::str::uuid7(),
        college_id: college.id,
        faculty_id: Some(faculty.id),
        school_id: None::<laravel::str::Uuid>,
        code: "CSC".to_string(),
        name: "Computer Science".to_string(),
        status: "active".to_string(),
    })
    .await?;

    let programme = create!(Programme {
        id: laravel::str::uuid7(),
        college_id: college.id,
        department_id: Some(department.id),
        code: "ND-CSC".to_string(),
        name: "ND Computer Science".to_string(),
        award: Some("ND".to_string()),
        duration_years: Some(2i16),
        status: "active".to_string(),
    })
    .await?;

    let session = create!(AcademicSession {
        id: laravel::str::uuid7(),
        college_id: college.id,
        code: "2025/2026".to_string(),
        name: "2025/2026 Academic Session".to_string(),
        starts_on: None::<laravel::time::civil::Date>,
        ends_on: None::<laravel::time::civil::Date>,
        is_current: true,
        status: "active".to_string(),
    })
    .await?;

    let semester = create!(Semester {
        id: laravel::str::uuid7(),
        college_id: college.id,
        name: "First Semester".to_string(),
        sequence: 1i16,
        status: "active".to_string(),
    })
    .await?;

    create!(Semester {
        id: laravel::str::uuid7(),
        college_id: college.id,
        name: "Second Semester".to_string(),
        sequence: 2i16,
        status: "active".to_string(),
    })
    .await?;

    let level = create!(AcademicLevel {
        id: laravel::str::uuid7(),
        college_id: college.id,
        code: "ND1".to_string(),
        name: "ND Year 1".to_string(),
        sequence: 100i16,
        status: "active".to_string(),
    })
    .await?;

    create!(AcademicLevel {
        id: laravel::str::uuid7(),
        college_id: college.id,
        code: "ND2".to_string(),
        name: "ND Year 2".to_string(),
        sequence: 200i16,
        status: "active".to_string(),
    })
    .await?;

    let course = create!(Course {
        id: laravel::str::uuid7(),
        college_id: college.id,
        department_id: Some(department.id),
        programme_id: Some(programme.id),
        level_id: Some(level.id),
        semester_id: Some(semester.id),
        code: "CSC101".to_string(),
        name: "Introduction to Computer Science".to_string(),
        credit_units: Some(3i16),
        status: "active".to_string(),
    })
    .await?;

    // Dedicated college-admin (not platform) + lecturer for role walkthroughs.
    ensure_demo_staff_users(
        &college,
        college_admin_role_id,
        lecturer_role_id,
        Some(department.id),
        Some(course.id),
    )
    .await?;

    let ada = create!(Candidate {
        id: laravel::str::uuid7(),
        college_id: college.id,
        department_id: Some(department.id),
        programme_id: Some(programme.id),
        level_id: Some(level.id),
        entry_session_id: Some(session.id),
        candidate_number: "FCT/CSC/25/0001".to_string(),
        candidate_type: "student".to_string(),
        first_name: "Ada".to_string(),
        last_name: "Lovelace".to_string(),
        other_names: None::<String>,
        email: Some("ada@example.com".to_string()),
        phone: None::<String>,
        gender: Some("female".to_string()),
        status: "active".to_string(),
        meta: None::<laravel::db::Json<serde_json::Value>>,
    })
    .await?;

    let alan = create!(Candidate {
        id: laravel::str::uuid7(),
        college_id: college.id,
        department_id: Some(department.id),
        programme_id: Some(programme.id),
        level_id: Some(level.id),
        entry_session_id: Some(session.id),
        candidate_number: "FCT/CSC/25/0002".to_string(),
        candidate_type: "student".to_string(),
        first_name: "Alan".to_string(),
        last_name: "Turing".to_string(),
        other_names: None::<String>,
        email: Some("alan@example.com".to_string()),
        phone: None::<String>,
        gender: Some("male".to_string()),
        status: "active".to_string(),
        meta: None::<laravel::db::Json<serde_json::Value>>,
    })
    .await?;

    for candidate in [&ada, &alan] {
        create!(Registration {
            id: laravel::str::uuid7(),
            college_id: college.id,
            candidate_id: candidate.id,
            mode: "course".to_string(),
            label: None::<String>,
            examination_id: None::<laravel::str::Uuid>,
            course_id: Some(course.id),
            session_id: Some(session.id),
            semester_id: Some(semester.id),
            status: "registered".to_string(),
            registered_at: Some(laravel::now()),
            meta: None::<laravel::db::Json<serde_json::Value>>,
        })
        .await?;
    }

    // M3 question bank demo
    let bank = create!(QuestionBank {
        id: laravel::str::uuid7(),
        college_id: college.id,
        department_id: Some(department.id),
        course_id: Some(course.id),
        name: "CSC101 Question Bank".to_string(),
        description: Some("Intro CSC demo bank".to_string()),
        status: "active".to_string(),
    })
    .await?;

    let topic = create!(QuestionTopic {
        id: laravel::str::uuid7(),
        college_id: college.id,
        bank_id: Some(bank.id),
        course_id: Some(course.id),
        parent_id: None::<laravel::str::Uuid>,
        name: "Introduction".to_string(),
        status: "active".to_string(),
    })
    .await?;

    let q1 = question_service::create_question(
        college.id,
        &admin,
        QuestionInput {
            bank_id: bank.id,
            department_id: Some(department.id),
            course_id: Some(course.id),
            topic_id: Some(topic.id),
            question_type: "single_choice".to_string(),
            stem: "What does CPU stand for?".to_string(),
            stem_format: "html".to_string(),
            marks: question_service::parse_marks(Some(1.0)),
            difficulty: "easy".to_string(),
            explanation: Some("Central Processing Unit".to_string()),
            status: "approved".to_string(),
            options: vec![
                OptionInput {
                    label: Some("A".into()),
                    content: "Central Processing Unit".into(),
                    sort_order: 0,
                    is_correct: true,
                },
                OptionInput {
                    label: Some("B".into()),
                    content: "Computer Personal Unit".into(),
                    sort_order: 1,
                    is_correct: false,
                },
            ],
            answer: None,
            tags: vec!["basics".into()],
            meta: None,
        },
    )
    .await?;

    let _ = question_service::create_question(
        college.id,
        &admin,
        QuestionInput {
            bank_id: bank.id,
            department_id: Some(department.id),
            course_id: Some(course.id),
            topic_id: Some(topic.id),
            question_type: "true_false".to_string(),
            stem: "RAM is volatile memory.".to_string(),
            stem_format: "html".to_string(),
            marks: question_service::parse_marks(Some(1.0)),
            difficulty: "easy".to_string(),
            explanation: None,
            status: "draft".to_string(),
            options: vec![
                OptionInput {
                    label: Some("A".into()),
                    content: "True".into(),
                    sort_order: 0,
                    is_correct: true,
                },
                OptionInput {
                    label: Some("B".into()),
                    content: "False".into(),
                    sort_order: 1,
                    is_correct: false,
                },
            ],
            answer: None,
            tags: vec!["memory".into()],
            meta: None,
        },
    )
    .await?;

    let _ = question_service::create_question(
        college.id,
        &admin,
        QuestionInput {
            bank_id: bank.id,
            department_id: Some(department.id),
            course_id: Some(course.id),
            topic_id: Some(topic.id),
            question_type: "short_answer".to_string(),
            stem: "Name one input device.".to_string(),
            stem_format: "html".to_string(),
            marks: question_service::parse_marks(Some(2.0)),
            difficulty: "medium".to_string(),
            explanation: None,
            status: "in_review".to_string(),
            options: vec![],
            answer: Some(serde_json::json!({ "accepted": ["keyboard", "mouse", "scanner"] })),
            tags: vec!["hardware".into()],
            meta: None,
        },
    )
    .await?;

    let _ = q1;

    // PHP DemoTenant bulk parity (candidates / questions / exams)
    bulk_demo::seed_candidates_bulk(
        college.id,
        department.id,
        programme.id,
        level.id,
        session.id,
        semester.id,
        course.id,
    )
    .await?;
    bulk_demo::seed_questions_bulk(college.id, &admin, &bank, department.id, course.id).await?;
    bulk_demo::seed_examinations_demo(&college, &admin, &bank, Some(course.id)).await?;

    // M5 examination centres demo (Phase 09 / PHP CentreDemoSeeder parity)
    seed_centre_demo(&admin, college.id).await?;

    Ok(())
}

const CENTRE_TARGET_COUNT: usize = 50;

const CENTRE_CITIES: &[(&str, &str)] = &[
    ("Abuja", "NG"),
    ("Lagos", "NG"),
    ("Kaduna", "NG"),
    ("Kano", "NG"),
    ("Ibadan", "NG"),
    ("Port Harcourt", "NG"),
    ("Enugu", "NG"),
    ("Jos", "NG"),
    ("Benin City", "NG"),
    ("Maiduguri", "NG"),
];

async fn seed_centre_demo(admin: &User, college_id: laravel::str::Uuid) -> laravel::Result<()> {
    type CentreDef = (
        String,
        String,
        String,
        Option<laravel::str::Uuid>,
        String,
        i32,
        Option<String>,
        String,
        bool,
        Option<String>,
    );

    let mut defs: Vec<CentreDef> = vec![
        (
            "MAIN".into(),
            "Main Exam Centre".into(),
            "college_owned".into(),
            Some(college_id),
            "Abuja".into(),
            500,
            Some("Main Campus CBT Hall".into()),
            "active".into(),
            false,
            Some("MAIN-SRV-01".into()),
        ),
        (
            "ENG".into(),
            "Engineering CBT Centre".into(),
            "college_owned".into(),
            Some(college_id),
            "Abuja".into(),
            300,
            Some("Engineering Block A".into()),
            "active".into(),
            false,
            Some("ENG-SRV-01".into()),
        ),
        (
            "CITY".into(),
            "City CBT Services".into(),
            "commercial".into(),
            None,
            "Abuja".into(),
            1000,
            Some("Central Business District".into()),
            "active".into(),
            true,
            Some("CITY-SRV-01".into()),
        ),
        (
            "NORTH".into(),
            "North District Centre".into(),
            "commercial".into(),
            None,
            "Kaduna".into(),
            250,
            Some("North District Plaza".into()),
            "approved".into(),
            true,
            None,
        ),
        (
            "WEST".into(),
            "West Campus Centre".into(),
            "college_owned".into(),
            Some(college_id),
            "Abuja".into(),
            400,
            None,
            "pending".into(),
            false,
            None,
        ),
    ];

    let mut i = 1usize;
    while defs.len() < CENTRE_TARGET_COUNT {
        let code = format!("CTR-{i:02}");
        i += 1;
        if defs.iter().any(|(c, ..)| c == &code) {
            continue;
        }
        let (city, country) = CENTRE_CITIES[(i - 1) % CENTRE_CITIES.len()];
        let commercial = i % 4 == 0;
        let advance = match i % 5 {
            0 => "pending",
            1 => "approved",
            _ => "active",
        };
        let name = if commercial {
            format!("Commercial Hall {i:02}")
        } else {
            format!("Campus Centre {i:02}")
        };
        defs.push((
            code.clone(),
            name,
            if commercial {
                "commercial".into()
            } else {
                "college_owned".into()
            },
            if commercial {
                None
            } else {
                Some(college_id)
            },
            city.to_string(),
            100 + (((i * 37) % 900) as i32),
            Some(format!("{city} Examination Complex")),
            advance.into(),
            commercial && matches!(advance, "approved" | "active"),
            if advance == "active" {
                Some(format!("{code}-SRV-01"))
            } else {
                None
            },
        ));
        let _ = country;
    }

    for (code, name, centre_type, owner, city, capacity, address, advance, authorize, server_code) in
        defs
    {
        seed_one_centre(
            admin,
            college_id,
            &code,
            &name,
            &centre_type,
            owner,
            &city,
            capacity,
            address.as_deref(),
            &advance,
            authorize,
            server_code.as_deref(),
        )
        .await?;
    }

    Ok(())
}

/// Idempotent demo staff: college admin + lecturer for FCT walkthroughs.
#[seeder(without_events)]
pub async fn demo_college_users() -> laravel::Result<()> {
    let Some(college) = College::query()
        .filter(College::code.eq("FCT".to_string()))
        .first()
        .await?
    else {
        return Ok(());
    };

    let college_admin_role_id = Role::query()
        .filter(Role::slug.eq("college-admin".to_string()))
        .first()
        .await?
        .map(|r| r.id);
    let lecturer_role_id = Role::query()
        .filter(Role::slug.eq("lecturer".to_string()))
        .first()
        .await?
        .map(|r| r.id);

    let department_id = Department::query()
        .filter(Department::college_id.eq(college.id))
        .filter(Department::code.eq("CSC".to_string()))
        .first()
        .await?
        .map(|d| d.id);
    let course_id = Course::query()
        .filter(Course::college_id.eq(college.id))
        .filter(Course::code.eq("CSC101".to_string()))
        .first()
        .await?
        .map(|c| c.id);

    ensure_demo_staff_users(
        &college,
        college_admin_role_id,
        lecturer_role_id,
        department_id,
        course_id,
    )
    .await?;

    Ok(())
}

async fn ensure_demo_staff_users(
    college: &College,
    college_admin_role_id: Option<laravel::str::Uuid>,
    lecturer_role_id: Option<laravel::str::Uuid>,
    department_id: Option<laravel::str::Uuid>,
    course_id: Option<laravel::str::Uuid>,
) -> laravel::Result<()> {
    async fn ensure_user(
        email: &str,
        name: &str,
        staff_number: &str,
        college_id: laravel::str::Uuid,
        role_id: Option<laravel::str::Uuid>,
        department_id: Option<laravel::str::Uuid>,
        course_id: Option<laravel::str::Uuid>,
    ) -> laravel::Result<()> {
        let user = if let Some(existing) = User::query()
            .filter(User::email.eq(email.to_string()))
            .first()
            .await?
        {
            existing
        } else {
            create!(User::factory() {
                uuid: laravel::str::uuid7(),
                name: name,
                email: email,
                password: "password",
                is_platform_admin: false,
                status: "active",
            })
            .await?
        };

        let membership = if let Some(existing) = CollegeUser::query()
            .filter(CollegeUser::college_id.eq(college_id))
            .filter(CollegeUser::user_id.eq(user.id))
            .first()
            .await?
        {
            existing
        } else {
            create!(CollegeUser {
                id: laravel::str::uuid7(),
                college_id,
                user_id: user.id,
                status: "active".to_string(),
                staff_number: Some(staff_number.to_string()),
            })
            .await?
        };

        let Some(role_id) = role_id else {
            return Ok(());
        };

        let has_role = CollegeUserRole::query()
            .filter(CollegeUserRole::college_user_id.eq(membership.id))
            .filter(CollegeUserRole::role_id.eq(role_id))
            .first()
            .await?
            .is_some();
        if !has_role {
            create!(CollegeUserRole {
                id: laravel::str::uuid7(),
                college_user_id: membership.id,
                role_id,
                department_id,
                course_id,
            })
            .await?;
        }

        Ok(())
    }

    ensure_user(
        "college.admin@fct.local",
        "FCT College Admin",
        "CADM-001",
        college.id,
        college_admin_role_id,
        None,
        None,
    )
    .await?;

    ensure_user(
        "lecturer@fct.local",
        "CSC Lecturer",
        "LEC-CSC-001",
        college.id,
        lecturer_role_id,
        department_id,
        course_id,
    )
    .await?;

    Ok(())
}

async fn seed_one_centre(
    admin: &User,
    college_id: laravel::str::Uuid,
    code: &str,
    name: &str,
    centre_type: &str,
    owner: Option<laravel::str::Uuid>,
    city: &str,
    capacity: i32,
    address: Option<&str>,
    advance: &str,
    authorize: bool,
    server_code: Option<&str>,
) -> laravel::Result<()> {
    centre_service::create_centre(
        admin,
        code.to_string(),
        name.to_string(),
        centre_type.to_string(),
        owner,
        capacity,
        Some(city.to_string()),
        Some("NG".to_string()),
        address.map(|s| s.to_string()),
    )
    .await?
    .expect("create centre");

    let mut centre = crate::models::ExaminationCentre::query()
        .filter(crate::models::ExaminationCentre::code.eq(code))
        .first()
        .await?
        .expect("centre");

    if authorize && centre_type == "commercial" {
        centre_service::authorize_college(
            &centre,
            college_id,
            admin,
            Some("Demo authorization for FCT".to_string()),
        )
        .await?
        .expect("authorize");
        centre = crate::models::ExaminationCentre::query()
            .filter(crate::models::ExaminationCentre::code.eq(code))
            .first()
            .await?
            .expect("centre");
    }

    if matches!(advance, "approved" | "active") {
        centre_service::approve(centre, admin).await?.expect("approve");
        centre = crate::models::ExaminationCentre::query()
            .filter(crate::models::ExaminationCentre::code.eq(code))
            .first()
            .await?
            .expect("centre");
    }
    if advance == "active" {
        centre_service::activate(centre, admin)
            .await?
            .expect("activate");
        centre = crate::models::ExaminationCentre::query()
            .filter(crate::models::ExaminationCentre::code.eq(code))
            .first()
            .await?
            .expect("centre");
    }

    if let Some(server_code) = server_code {
        let (server, _) = centre_service::register_server(
            &centre,
            admin,
            server_code.to_string(),
            Some(format!("{}.local", server_code.to_ascii_lowercase())),
            Some("0.1.0".to_string()),
        )
        .await?
        .expect("register server");
        centre_service::activate_server(server, admin)
            .await?
            .expect("activate server");
    }

    Ok(())
}
