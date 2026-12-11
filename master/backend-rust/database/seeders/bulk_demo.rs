//! PHP DemoTenant bulk parity: candidates, questions, examinations.

use laravel::db::Json;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use serde_json::{Value, json};

use crate::models::{
    AcademicSession, Candidate, College, Examination, Question, QuestionBank, QuestionTopic,
    Registration, Semester, User,
};
use crate::support::examination_service;
use crate::support::question_service::{self, OptionInput, QuestionInput};
use crate::support::question_types;

pub const CANDIDATE_TARGET: usize = 1000;
pub const QUESTION_TARGET: usize = 300;

const FIRST_NAMES: &[&str] = &[
    "Chinedu", "Amina", "Tunde", "Ngozi", "Ibrahim", "Fatima", "Emeka", "Aisha", "Obinna",
    "Zainab", "Kunle", "Blessing", "Yusuf", "Chioma", "Sani", "Adaobi", "Bola", "Halima",
    "Ifeanyi", "Ruth", "Musa", "Grace", "Segun", "Maryam", "Uche", "Hauwa", "Femi", "Joy",
    "Bashir", "Amaka",
];

const LAST_NAMES: &[&str] = &[
    "Okafor", "Bello", "Adeyemi", "Okeke", "Mohammed", "Ibrahim", "Nwosu", "Abubakar",
    "Ogunleye", "Suleiman", "Eze", "Abdullahi", "Okonkwo", "Aliyu", "Adebayo", "Umar",
    "Chukwu", "Garba", "Balogun", "Yusuf", "Nnamdi", "Danladi", "Afolabi", "Lawal",
];

const TOPIC_DEFS: &[(&str, &str)] = &[
    ("INTRO", "Computing Fundamentals"),
    ("HW", "Computer Hardware"),
    ("SW", "Software & OS"),
    ("NET", "Networks & Internet"),
    ("DATA", "Data & Algorithms"),
    ("SEC", "Security Basics"),
];

pub async fn seed_candidates_bulk(
    college_id: Uuid,
    department_id: Uuid,
    programme_id: Uuid,
    level_id: Uuid,
    session_id: Uuid,
    semester_id: Uuid,
    course_id: Uuid,
) -> laravel::Result<()> {
    let existing = Candidate::query()
        .filter(Candidate::college_id.eq(college_id))
        .get()
        .await?
        .len();
    if existing >= CANDIDATE_TARGET {
        return Ok(());
    }

    let genders = [Some("male"), Some("female"), None];
    let statuses = ["active", "active", "active", "active", "inactive", "suspended"];
    let start = existing + 1;

    for n in start..=CANDIDATE_TARGET {
        let first = FIRST_NAMES[(n - 1) % FIRST_NAMES.len()];
        let last = LAST_NAMES[((n - 1) * 3) % LAST_NAMES.len()];
        let candidate = create!(Candidate {
            id: laravel::str::uuid7(),
            college_id,
            department_id: Some(department_id),
            programme_id: Some(programme_id),
            level_id: Some(level_id),
            entry_session_id: Some(session_id),
            candidate_number: format!("FCT/CSC/25/{n:04}"),
            candidate_type: "student".to_string(),
            first_name: first.to_string(),
            last_name: last.to_string(),
            other_names: None::<String>,
            email: Some(format!(
                "{}.{}.{}@candidate.fct.local",
                first.to_ascii_lowercase(),
                last.to_ascii_lowercase(),
                n
            )),
            phone: Some(format!("080{:08}", 10_000_000 + n)),
            gender: genders[n % genders.len()].map(|s| s.to_string()),
            status: statuses[n % statuses.len()].to_string(),
            meta: None::<Json<Value>>,
        })
        .await?;

        create!(Registration {
            id: laravel::str::uuid7(),
            college_id,
            candidate_id: candidate.id,
            mode: "course".to_string(),
            label: None::<String>,
            examination_id: None::<Uuid>,
            course_id: Some(course_id),
            session_id: Some(session_id),
            semester_id: Some(semester_id),
            status: "registered".to_string(),
            registered_at: Some(laravel::now()),
            meta: None::<Json<Value>>,
        })
        .await?;
    }

    Ok(())
}

pub async fn seed_questions_bulk(
    college_id: Uuid,
    admin: &User,
    bank: &QuestionBank,
    department_id: Uuid,
    course_id: Uuid,
) -> laravel::Result<()> {
    let mut topic_ids = Vec::new();
    for (_code, name) in TOPIC_DEFS {
        let existing = QuestionTopic::query()
            .filter(QuestionTopic::college_id.eq(college_id))
            .filter(QuestionTopic::bank_id.eq(bank.id))
            .filter(QuestionTopic::name.eq((*name).to_string()))
            .first()
            .await?;
        let topic = if let Some(topic) = existing {
            topic
        } else {
            create!(QuestionTopic {
                id: laravel::str::uuid7(),
                college_id,
                bank_id: Some(bank.id),
                course_id: Some(course_id),
                parent_id: None::<Uuid>,
                name: (*name).to_string(),
                status: "active".to_string(),
            })
            .await?
        };
        topic_ids.push(topic.id);
    }

    let existing = Question::query()
        .filter(Question::bank_id.eq(bank.id))
        .filter(Question::is_latest.eq(true))
        .get()
        .await?
        .len();
    if existing >= QUESTION_TARGET {
        return Ok(());
    }

    let to_create = QUESTION_TARGET - existing;
    let type_count = question_types::ALL.len();
    let per_type = to_create / type_count;
    let remainder = to_create % type_count;
    let difficulties = ["easy", "medium", "hard"];
    let statuses = ["draft", "in_review", "approved", "approved", "approved"];

    for (type_index, qtype) in question_types::ALL.iter().enumerate() {
        let count = per_type + if type_index < remainder { 1 } else { 0 };
        for i in 1..=count {
            let topic_id = topic_ids[(type_index + i) % topic_ids.len()];
            let (stem, options, answer, tags, marks) = payload_for(qtype, i);
            question_service::create_question(
                college_id,
                admin,
                QuestionInput {
                    bank_id: bank.id,
                    department_id: Some(department_id),
                    course_id: Some(course_id),
                    topic_id: Some(topic_id),
                    question_type: (*qtype).to_string(),
                    stem,
                    stem_format: "html".to_string(),
                    marks: question_service::parse_marks(Some(marks)),
                    difficulty: difficulties[(i + type_index) % 3].to_string(),
                    explanation: Some(format!("Seeded {qtype} explanation #{i}")),
                    status: statuses[(i + type_index) % statuses.len()].to_string(),
                    options,
                    answer,
                    tags,
                    meta: Some(json!({ "seed": "bulk", "type_index": i })),
                },
            )
            .await?;
        }
    }
    Ok(())
}

fn payload_for(
    qtype: &str,
    n: usize,
) -> (
    String,
    Vec<OptionInput>,
    Option<Value>,
    Vec<String>,
    f64,
) {
    match qtype {
        "single_choice" | "image" | "mathematical" => (
            format!("<p>Demo {qtype} question #{n}</p>"),
            vec![
                OptionInput {
                    label: Some("A".into()),
                    content: "Wrong A".into(),
                    sort_order: 0,
                    is_correct: false,
                },
                OptionInput {
                    label: Some("B".into()),
                    content: "Correct B".into(),
                    sort_order: 1,
                    is_correct: true,
                },
                OptionInput {
                    label: Some("C".into()),
                    content: "Wrong C".into(),
                    sort_order: 2,
                    is_correct: false,
                },
                OptionInput {
                    label: Some("D".into()),
                    content: "Wrong D".into(),
                    sort_order: 3,
                    is_correct: false,
                },
            ],
            None,
            vec!["mcq".into(), qtype.into()],
            1.0,
        ),
        "multiple_select" => (
            format!("<p>Select all that apply #{n}</p>"),
            vec![
                OptionInput {
                    label: Some("A".into()),
                    content: "Yes 1".into(),
                    sort_order: 0,
                    is_correct: true,
                },
                OptionInput {
                    label: Some("B".into()),
                    content: "No".into(),
                    sort_order: 1,
                    is_correct: false,
                },
                OptionInput {
                    label: Some("C".into()),
                    content: "Yes 2".into(),
                    sort_order: 2,
                    is_correct: true,
                },
                OptionInput {
                    label: Some("D".into()),
                    content: "No 2".into(),
                    sort_order: 3,
                    is_correct: false,
                },
            ],
            None,
            vec!["multi".into()],
            2.0,
        ),
        "true_false" => (
            format!("<p>True or false statement #{n}</p>"),
            vec![
                OptionInput {
                    label: Some("T".into()),
                    content: "True".into(),
                    sort_order: 0,
                    is_correct: true,
                },
                OptionInput {
                    label: Some("F".into()),
                    content: "False".into(),
                    sort_order: 1,
                    is_correct: false,
                },
            ],
            None,
            vec!["tf".into()],
            1.0,
        ),
        "fill_blank" | "short_answer" => (
            format!("<p>Short response #{n}</p>"),
            vec![],
            Some(json!({ "accepted": [format!("answer-{n}"), "alias"] })),
            vec!["short".into()],
            2.0,
        ),
        "essay" => (
            format!("<p>Essay prompt #{n}</p>"),
            vec![],
            Some(json!({ "rubric": "Score for clarity and correctness." })),
            vec!["essay".into()],
            5.0,
        ),
        "matching" => (
            format!("<p>Match the pairs #{n}</p>"),
            vec![],
            Some(json!({
                "pairs": [
                    {"left": "CPU", "right": "Processor"},
                    {"left": "RAM", "right": "Memory"},
                    {"left": "SSD", "right": "Storage"}
                ]
            })),
            vec!["match".into()],
            3.0,
        ),
        "ordering" => (
            format!("<p>Order the steps #{n}</p>"),
            vec![],
            Some(json!({ "order": ["Boot", "Login", "Open app", "Save"] })),
            vec!["order".into()],
            3.0,
        ),
        _ => (
            format!("<p>Untitled #{n}</p>"),
            vec![],
            None,
            vec!["misc".into()],
            1.0,
        ),
    }
}

pub async fn seed_examinations_demo(
    college: &College,
    admin: &User,
    bank: &QuestionBank,
    course_id: Option<Uuid>,
) -> laravel::Result<()> {
    let existing = Examination::query()
        .filter(Examination::college_id.eq(college.id))
        .get()
        .await?
        .len();
    if existing >= 15 {
        return Ok(());
    }

    let questions = Question::query()
        .filter(Question::college_id.eq(college.id))
        .filter(Question::bank_id.eq(bank.id))
        .filter(Question::is_latest.eq(true))
        .order_by(Question::created_at)
        .get()
        .await?;
    if questions.is_empty() {
        return Ok(());
    }

    let session_id = AcademicSession::query()
        .filter(AcademicSession::college_id.eq(college.id))
        .order_by(AcademicSession::is_current.desc())
        .first()
        .await?
        .map(|s| s.id);
    let semester_id = Semester::query()
        .filter(Semester::college_id.eq(college.id))
        .order_by(Semester::sequence)
        .first()
        .await?
        .map(|s| s.id);

    let defs: &[(&str, &str, &str, i32, Option<&str>)] = &[
        ("CSC101-CA1", "CSC101 Continuous Assessment 1", "draft", 60, None),
        ("CSC101-CA2", "CSC101 Continuous Assessment 2", "draft", 45, None),
        ("CSC101-QUIZ1", "CSC101 Pop Quiz — Hardware", "draft", 20, None),
        ("CSC101-QUIZ2", "CSC101 Pop Quiz — Networks", "draft", 25, None),
        ("CSC101-MID", "CSC101 Mid-Semester Examination", "submitted", 90, None),
        ("CSC101-PRACTICE", "CSC101 Practice Test", "submitted", 40, None),
        ("CSC101-MOCK", "CSC101 Mock Examination", "submitted", 120, None),
        ("CSC101-REV1", "CSC101 Review Paper A", "in_review", 75, None),
        ("CSC101-REV2", "CSC101 Review Paper B", "in_review", 75, None),
        (
            "CSC101-RET1",
            "CSC101 Returned Draft — Fix Marks",
            "returned",
            60,
            Some("Total marks do not match selected items. Adjust allocation."),
        ),
        (
            "CSC101-RET2",
            "CSC101 Returned Draft — Instructions",
            "returned",
            50,
            Some("Add clearer student instructions and centre notes."),
        ),
        ("CSC101-APR1", "CSC101 Approved Semester Test", "approved", 90, None),
        ("CSC101-APR2", "CSC101 Approved Resit Paper", "approved", 90, None),
        (
            "CSC101-PUB1",
            "CSC101 Published First Semester Exam",
            "published",
            120,
            None,
        ),
        (
            "CSC101-PUB2",
            "CSC101 Published Make-up Exam",
            "published",
            100,
            None,
        ),
    ];

    for (index, (_code, title, target, minutes, reason)) in defs.iter().enumerate() {
        if Examination::query()
            .filter(Examination::college_id.eq(college.id))
            .filter(Examination::title.eq((*title).to_string()))
            .first()
            .await?
            .is_some()
        {
            continue;
        }

        let detail = examination_service::create_exam(
            college.id,
            admin,
            (*title).to_string(),
            Some("academic".to_string()),
            *minutes,
            index % 2 == 0,
            true,
            Some(json!([
                { "code": "MAIN", "name": "Main Exam Centre" },
                { "code": "ENG", "name": "Engineering CBT Centre" }
            ])),
            course_id,
            None,
            session_id,
            semester_id,
            None,
            1,
        )
        .await?;

        let exam_id = parse_uuid(&detail["id"]).expect("exam id");
        let section_id = parse_uuid(&detail["sections"][0]["id"]).expect("section id");

        let qlen = questions.len();
        let start = (index * 4) % qlen.saturating_sub(5).max(1);
        let rows: Vec<(Uuid, Option<Uuid>, Option<Decimal>)> = questions
            .iter()
            .cycle()
            .skip(start)
            .take(6)
            .map(|q| (q.id, Some(section_id), None))
            .collect();

        let exam = Examination::find(exam_id).await?.expect("exam");
        examination_service::add_items(exam, rows)
            .await?
            .expect("add items");

        if index % 3 == 0 {
            let exam = Examination::find(exam_id).await?.expect("exam");
            examination_service::add_pool(
                exam,
                Some(section_id),
                Some(bank.id),
                None,
                Some(["easy", "medium", "hard"][index % 3].to_string()),
                (3 + (index % 3)) as i16,
                Some(question_service::parse_marks(Some(1.0))),
                Some(format!("Seeded pool {title}")),
            )
            .await?
            .expect("add pool");
        }

        examination_service::recompute_total_marks(exam_id).await?;
        advance_exam(exam_id, admin, &college.settings, target, *reason).await?;
    }

    Ok(())
}

fn parse_uuid(value: &Value) -> Option<Uuid> {
    value.as_str()?.parse().ok()
}

async fn advance_exam(
    exam_id: Uuid,
    actor: &User,
    college_settings: &Option<Json<Value>>,
    target: &str,
    reason: Option<&str>,
) -> laravel::Result<()> {
    if target == "draft" {
        return Ok(());
    }

    let exam = Examination::find(exam_id).await?.expect("exam");
    examination_service::submit(exam, actor).await?.expect("submit");

    if target == "submitted" {
        return Ok(());
    }

    let exam = Examination::find(exam_id).await?.expect("exam");
    if target == "returned" {
        examination_service::return_exam(
            exam,
            actor,
            reason.unwrap_or("Please revise and resubmit.").to_string(),
        )
        .await?
        .expect("return");
        return Ok(());
    }

    examination_service::start_review(exam, actor)
        .await?
        .expect("review");
    if target == "in_review" {
        return Ok(());
    }

    let exam = Examination::find(exam_id).await?.expect("exam");
    examination_service::approve(exam, actor, Some("Seeded approval".into()))
        .await?
        .expect("approve");
    if target == "approved" {
        return Ok(());
    }

    if target == "published" {
        let exam = Examination::find(exam_id).await?.expect("exam");
        examination_service::publish(exam, actor, college_settings, false)
            .await?
            .expect("publish");
    }

    Ok(())
}
