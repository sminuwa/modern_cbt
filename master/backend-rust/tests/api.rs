use laravel::testing::prelude::*;

use app::models::{College, CollegeUser, CollegeUserRole, Permission, Role, User};

#[laravel::test]
async fn health_reports_ok(app: Application) {
    app.get("/api/v1/health")
        .await
        .assert_ok()
        .assert_json(json!({
            "status": "ok",
            "service": "cbt-master",
            "stack": "laravel-rust",
        }));
}

#[laravel::test]
async fn version_reports_laravel_rust(app: Application) {
    app.get("/api/v1/version")
        .await
        .assert_ok()
        .assert_json(json!({
            "laravel": laravel::VERSION,
            "stack": "laravel-rust",
            "phase": "M5",
        }));
}

#[laravel::test]
async fn login_issues_bearer_token(app: Application) {
    User::factory()
        .state(|user, _| {
            user.uuid(laravel::str::uuid7())
                .email("admin@cbt.local")
                .password("password")
                .is_platform_admin(true)
                .status("active")
        })
        .create()
        .await
        .unwrap();

    let response = app
        .post("/api/v1/auth/login")
        .json(json!({
            "email": "admin@cbt.local",
            "password": "password",
        }))
        .await;
    response.assert_ok();
    let body = response.json();
    assert!(body["data"]["token"].as_str().unwrap().contains('|'));
    assert_eq!(body["data"]["token_type"], "Bearer");
    assert_eq!(body["data"]["user"]["email"], "admin@cbt.local");
}

#[laravel::test]
async fn me_includes_college_membership_and_permissions(app: Application) {
    let permission = laravel::model::create!(Permission {
        id: laravel::str::uuid7(),
        name: "Manage users".to_string(),
        slug: "users.manage".to_string(),
        group: Some("users".to_string()),
    })
    .await
    .unwrap();

    let role = laravel::model::create!(Role {
        id: laravel::str::uuid7(),
        college_id: None::<laravel::str::Uuid>,
        name: "College Administrator".to_string(),
        slug: "college-admin".to_string(),
        is_system: true,
    })
    .await
    .unwrap();
    role.permissions().attach(permission.id).await.unwrap();

    let user = User::factory()
        .state(|user, _| {
            user.uuid(laravel::str::uuid7())
                .email("dean@cbt.local")
                .password("password")
                .is_platform_admin(false)
                .status("active")
        })
        .create()
        .await
        .unwrap();

    let college = College::factory()
        .state(|college, _| {
            college
                .id(laravel::str::uuid7())
                .code("FCT")
                .name("FCT College")
                .slug("fct")
                .status("active")
        })
        .create()
        .await
        .unwrap();

    let membership = laravel::model::create!(CollegeUser {
        id: laravel::str::uuid7(),
        college_id: college.id,
        user_id: user.id,
        status: "active".to_string(),
        staff_number: Some("STF-1".to_string()),
    })
    .await
    .unwrap();

    laravel::model::create!(CollegeUserRole {
        id: laravel::str::uuid7(),
        college_user_id: membership.id,
        role_id: role.id,
        department_id: None::<laravel::str::Uuid>,
        course_id: None::<laravel::str::Uuid>,
    })
    .await
    .unwrap();

    let login_response = app
        .post("/api/v1/auth/login")
        .json(json!({
            "email": "dean@cbt.local",
            "password": "password",
        }))
        .await;
    login_response.assert_ok();
    let token = login_response.json()["data"]["token"].as_str().unwrap().to_string();

    let me = app
        .get("/api/v1/auth/me")
        .header("Authorization", format!("Bearer {token}"))
        .await;
    me.assert_ok();
    let body = me.json();
    assert_eq!(body["data"]["colleges"][0]["college_id"], json!(college.id));
    assert!(
        body["data"]["colleges"][0]["permissions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p == "users.manage")
    );
    assert!(
        body["data"]["colleges"][0]["roles"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r == "college-admin")
    );

    app.get(format!("/api/v1/colleges/{}/roles", college.id))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .await
        .assert_ok();

    app.get(format!("/api/v1/colleges/{}/users", college.id))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .await
        .assert_ok();
}

#[laravel::test]
async fn colleges_require_auth_and_respect_tenant_header(app: Application) {
    User::factory()
        .state(|user, _| {
            user.uuid(laravel::str::uuid7())
                .email("officer@cbt.local")
                .password("password")
                .status("active")
                .is_platform_admin(true)
        })
        .create()
        .await
        .unwrap();

    let college = College::factory()
        .state(|college, _| {
            college
                .id(laravel::str::uuid7())
                .code("FCT")
                .name("FCT College")
                .slug("fct")
                .status("active")
        })
        .create()
        .await
        .unwrap();

    let login_response = app
        .post("/api/v1/auth/login")
        .json(json!({
            "email": "officer@cbt.local",
            "password": "password",
        }))
        .await;
    login_response.assert_ok();
    let login = login_response.json();
    let token = login["data"]["token"].as_str().unwrap();

    app.get("/api/v1/colleges")
        .header("Authorization", format!("Bearer {token}"))
        .await
        .assert_ok();

    let other = laravel::str::uuid7();
    app.get(format!("/api/v1/colleges/{}", college.id))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", other.to_string())
        .await
        .assert_status(422);

    app.get(format!("/api/v1/colleges/{}", college.id))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .await
        .assert_ok();
}

async fn login_platform_admin(app: &Application) -> (String, College) {
    User::factory()
        .state(|user, _| {
            user.uuid(laravel::str::uuid7())
                .email("admin@cbt.local")
                .password("password")
                .is_platform_admin(true)
                .status("active")
        })
        .create()
        .await
        .unwrap();

    let college = College::factory()
        .state(|college, _| {
            college
                .id(laravel::str::uuid7())
                .code("FCT")
                .name("FCT College")
                .slug("fct")
                .status("active")
        })
        .create()
        .await
        .unwrap();

    let login = app
        .post("/api/v1/auth/login")
        .json(json!({
            "email": "admin@cbt.local",
            "password": "password",
        }))
        .await;
    login.assert_ok();
    let token = login.json()["data"]["token"].as_str().unwrap().to_string();
    (token, college)
}

#[laravel::test]
async fn academic_candidates_registrations_and_eligibility(app: Application) {
    let (token, college) = login_platform_admin(&app).await;

    let faculty = app
        .post(format!("/api/v1/colleges/{}/faculties", college.id))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .json(json!({ "code": "SET", "name": "School of Engineering" }))
        .await;
    faculty.assert_created();

    let dept = app
        .post(format!("/api/v1/colleges/{}/departments", college.id))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .json(json!({ "code": "CSC", "name": "Computer Science" }))
        .await;
    dept.assert_created();
    let department_id = dept.json()["data"]["id"].clone();

    let programme = app
        .post(format!("/api/v1/colleges/{}/programmes", college.id))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .json(json!({
            "code": "ND-CSC",
            "name": "ND Computer Science",
            "department_id": department_id,
            "award": "ND",
        }))
        .await;
    programme.assert_created();
    let programme_id = programme.json()["data"]["id"].clone();

    let session = app
        .post(format!("/api/v1/colleges/{}/sessions", college.id))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .json(json!({ "code": "2025/2026", "name": "2025/2026", "is_current": true }))
        .await;
    session.assert_created();
    let session_id = session.json()["data"]["id"].clone();

    let semester = app
        .post(format!("/api/v1/colleges/{}/semesters", college.id))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .json(json!({ "code": "1", "name": "First Semester", "sequence": 1 }))
        .await;
    semester.assert_created();
    let semester_id = semester.json()["data"]["id"].clone();

    let level = app
        .post(format!("/api/v1/colleges/{}/levels", college.id))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .json(json!({ "code": "ND1", "name": "ND Year 1", "sequence": 100 }))
        .await;
    level.assert_created();
    let level_id = level.json()["data"]["id"].clone();

    let course = app
        .post(format!("/api/v1/colleges/{}/courses", college.id))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .json(json!({
            "code": "CSC101",
            "name": "Intro CSC",
            "department_id": department_id,
            "programme_id": programme_id,
            "level_id": level_id,
            "semester_id": semester_id,
            "credit_units": 3,
        }))
        .await;
    course.assert_created();
    let course_id = course.json()["data"]["id"].clone();

    let overview = app
        .get(format!("/api/v1/colleges/{}/academic", college.id))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .await;
    overview.assert_ok();
    assert_eq!(overview.json()["data"]["faculties"].as_array().unwrap().len(), 1);
    assert_eq!(overview.json()["data"]["courses"].as_array().unwrap().len(), 1);

    let c1 = app
        .post(format!("/api/v1/colleges/{}/candidates", college.id))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .json(json!({
            "candidate_number": "FCT/001",
            "first_name": "Ada",
            "last_name": "Lovelace",
            "email": "ada@example.com",
            "programme_id": programme_id,
            "department_id": department_id,
            "level_id": level_id,
            "entry_session_id": session_id,
        }))
        .await;
    c1.assert_created();
    let candidate_1 = c1.json()["data"]["id"].clone();

    let c2 = app
        .post(format!("/api/v1/colleges/{}/candidates", college.id))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .json(json!({
            "candidate_number": "FCT/002",
            "first_name": "Alan",
            "last_name": "Turing",
            "programme_id": programme_id,
            "department_id": department_id,
            "level_id": level_id,
            "entry_session_id": session_id,
        }))
        .await;
    c2.assert_created();
    let candidate_2 = c2.json()["data"]["id"].clone();

    let bulk = app
        .post(format!("/api/v1/colleges/{}/registrations/bulk", college.id))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .json(json!({
            "mode": "course",
            "course_id": course_id,
            "session_id": session_id,
            "semester_id": semester_id,
            "candidate_ids": [candidate_1, candidate_2],
        }))
        .await;
    bulk.assert_ok();
    assert_eq!(bulk.json()["data"]["created"], 2);

    let eligibility = app
        .get(format!(
            "/api/v1/colleges/{}/eligibility?mode=course&course_id={}&session_id={}&semester_id={}&level_id={}",
            college.id,
            course_id.as_str().unwrap(),
            session_id.as_str().unwrap(),
            semester_id.as_str().unwrap(),
            level_id.as_str().unwrap(),
        ))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .await;
    eligibility.assert_ok();
    assert_eq!(eligibility.json()["meta"]["count"], 2);

    let event_bulk = app
        .post(format!("/api/v1/colleges/{}/registrations/bulk", college.id))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .json(json!({
            "mode": "event",
            "label": "Staff Promotion 2026",
            "candidate_ids": [candidate_1],
        }))
        .await;
    event_bulk.assert_ok();
    assert_eq!(event_bulk.json()["data"]["created"], 1);

    let event_eligibility = app
        .get(format!(
            "/api/v1/colleges/{}/eligibility?mode=event&label=Staff%20Promotion%202026",
            college.id,
        ))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .await;
    event_eligibility.assert_ok();
    assert_eq!(event_eligibility.json()["meta"]["count"], 1);
}

#[laravel::test]
async fn question_bank_review_version_and_candidate_safe(app: Application) {
    let (token, college) = login_platform_admin(&app).await;

    let bank = app
        .post(format!("/api/v1/colleges/{}/question-banks", college.id))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .json(json!({ "name": "CSC101 Bank" }))
        .await;
    bank.assert_created();
    let bank_id = bank.json()["data"]["id"].clone();

    let topic = app
        .post(format!("/api/v1/colleges/{}/question-topics", college.id))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .json(json!({ "name": "Introduction", "bank_id": bank_id }))
        .await;
    topic.assert_created();
    let topic_id = topic.json()["data"]["id"].clone();

    let created = app
        .post(format!("/api/v1/colleges/{}/questions", college.id))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .json(json!({
            "bank_id": bank_id,
            "topic_id": topic_id,
            "type": "single_choice",
            "stem": "2 + 2 = ?",
            "difficulty": "easy",
            "tags": ["arith"],
            "options": [
                { "label": "A", "content": "3", "is_correct": false },
                { "label": "B", "content": "4", "is_correct": true }
            ]
        }))
        .await;
    created.assert_created();
    let question_id = created.json()["data"]["id"].as_str().unwrap().to_string();
    assert_eq!(created.json()["data"]["candidate_safe"], false);
    assert!(created.json()["data"]["options"].as_array().unwrap().iter().any(|o| o["is_correct"] == true));

    let reviewed = app
        .post(format!("/api/v1/colleges/{}/questions/{}/review", college.id, question_id))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .json(json!({ "status": "approved" }))
        .await;
    reviewed.assert_ok();
    assert_eq!(reviewed.json()["data"]["status"], "approved");

    let updated = app
        .patch(format!("/api/v1/colleges/{}/questions/{}", college.id, question_id))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .json(json!({
            "bank_id": bank_id,
            "topic_id": topic_id,
            "type": "single_choice",
            "stem": "2 + 2 equals?",
            "status": "draft",
            "options": [
                { "label": "A", "content": "3", "is_correct": false },
                { "label": "B", "content": "4", "is_correct": true }
            ]
        }))
        .await;
    updated.assert_ok();
    assert_eq!(updated.json()["data"]["version"], 2);
    assert_eq!(updated.json()["data"]["status"], "draft");
    assert_eq!(updated.json()["data"]["is_latest"], true);
    let v2_id = updated.json()["data"]["id"].as_str().unwrap().to_string();

    let versions = app
        .get(format!("/api/v1/colleges/{}/questions/{}/versions", college.id, question_id))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .await;
    versions.assert_ok();
    assert_eq!(versions.json()["data"].as_array().unwrap().len(), 2);

    let safe = app
        .get(format!(
            "/api/v1/colleges/{}/questions/{}?candidate_safe=1",
            college.id, v2_id
        ))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .await;
    safe.assert_ok();
    assert_eq!(safe.json()["data"]["candidate_safe"], true);
    assert!(safe.json()["data"]["answer"].is_null());
    assert!(safe.json()["data"]["explanation"].is_null());
    for opt in safe.json()["data"]["options"].as_array().unwrap() {
        assert!(opt.get("is_correct").is_none());
    }

    let banks = app
        .get(format!("/api/v1/colleges/{}/question-banks?options=1", college.id))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .await;
    banks.assert_ok();
    assert_eq!(banks.json()["data"]["banks"].as_array().unwrap().len(), 1);
    assert_eq!(banks.json()["data"]["topics"].as_array().unwrap().len(), 1);
}

#[laravel::test]
async fn examination_submit_preview_and_approval_publish(app: Application) {
    let (token, college) = login_platform_admin(&app).await;

    let bank = app
        .post(format!("/api/v1/colleges/{}/question-banks", college.id))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .json(json!({ "name": "Exam Bank" }))
        .await;
    bank.assert_created();
    let bank_id = bank.json()["data"]["id"].clone();

    let q1 = app
        .post(format!("/api/v1/colleges/{}/questions", college.id))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .json(json!({
            "bank_id": bank_id,
            "type": "single_choice",
            "stem": "2+2?",
            "marks": 2,
            "status": "approved",
            "options": [
                { "label": "A", "content": "3", "is_correct": false },
                { "label": "B", "content": "4", "is_correct": true }
            ],
            "explanation": "Basic arithmetic"
        }))
        .await;
    q1.assert_created();
    let q1_id = q1.json()["data"]["id"].clone();

    let q2 = app
        .post(format!("/api/v1/colleges/{}/questions", college.id))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .json(json!({
            "bank_id": bank_id,
            "type": "true_false",
            "stem": "Sky is blue.",
            "marks": 1,
            "status": "approved",
            "options": [
                { "label": "T", "content": "True", "is_correct": true },
                { "label": "F", "content": "False", "is_correct": false }
            ]
        }))
        .await;
    q2.assert_created();
    let q2_id = q2.json()["data"]["id"].clone();

    let exam = app
        .post(format!("/api/v1/colleges/{}/examinations", college.id))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .json(json!({
            "title": "CSC101 Continuous Assessment",
            "duration_minutes": 45,
            "shuffle_questions": true,
            "assigned_centres": [{ "code": "MAIN", "name": "Main Exam Centre" }]
        }))
        .await;
    exam.assert_created();
    assert_eq!(exam.json()["data"]["status"], "draft");
    assert_eq!(exam.json()["data"]["sections"].as_array().unwrap().len(), 1);
    let exam_id = exam.json()["data"]["id"].as_str().unwrap().to_string();
    let section_id = exam.json()["data"]["sections"][0]["id"].clone();

    let with_items = app
        .post(format!("/api/v1/colleges/{}/examinations/{}/items", college.id, exam_id))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .json(json!({
            "items": [
                { "question_id": q1_id, "section_id": section_id },
                { "question_id": q2_id, "section_id": section_id }
            ]
        }))
        .await;
    with_items.assert_ok();
    assert_eq!(with_items.json()["data"]["validation"]["ok"], true);

    let pool = app
        .post(format!("/api/v1/colleges/{}/examinations/{}/pools", college.id, exam_id))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .json(json!({
            "section_id": section_id,
            "bank_id": bank_id,
            "difficulty": "easy",
            "pick_count": 2,
            "marks_each": 1,
            "title": "Easy pool"
        }))
        .await;
    pool.assert_created();

    let preview = app
        .get(format!("/api/v1/colleges/{}/examinations/{}/preview", college.id, exam_id))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .await;
    preview.assert_ok();
    assert_eq!(preview.json()["data"]["candidate_safe"], true);
    let pq = &preview.json()["data"]["sections"][0]["items"][0]["question"];
    assert!(pq["answer"].is_null());
    assert!(pq["explanation"].is_null());
    for opt in pq["options"].as_array().unwrap() {
        assert!(opt.get("is_correct").is_none());
    }

    let submitted = app
        .post(format!("/api/v1/colleges/{}/examinations/{}/submit", college.id, exam_id))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .json(json!({}))
        .await;
    submitted.assert_ok();
    assert_eq!(submitted.json()["data"]["status"], "submitted");

    let locked_edit = app
        .post(format!("/api/v1/colleges/{}/examinations/{}/items", college.id, exam_id))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .json(json!({ "items": [{ "question_id": q1_id }] }))
        .await;
    locked_edit.assert_status(409);

    let blocked_publish = app
        .post(format!("/api/v1/colleges/{}/examinations/{}/publish", college.id, exam_id))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .json(json!({}))
        .await;
    blocked_publish.assert_status(409);

    app.post(format!("/api/v1/colleges/{}/examinations/{}/start-review", college.id, exam_id))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .json(json!({}))
        .await
        .assert_ok();

    app.post(format!("/api/v1/colleges/{}/examinations/{}/approve", college.id, exam_id))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .json(json!({ "notes": "Looks good" }))
        .await
        .assert_ok();

    let published = app
        .post(format!("/api/v1/colleges/{}/examinations/{}/publish", college.id, exam_id))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .json(json!({}))
        .await;
    published.assert_ok();
    assert_eq!(published.json()["data"]["examination"]["status"], "published");
    assert_eq!(
        published.json()["data"]["package"]["signature"]["algorithm"],
        "ed25519"
    );
    assert_eq!(published.json()["data"]["package"]["version"], "1.0.0");

    let packages = app
        .get(format!("/api/v1/colleges/{}/examination-packages", college.id))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .await;
    packages.assert_ok();
    assert_eq!(packages.json()["data"].as_array().unwrap().len(), 1);
}

#[laravel::test]
async fn centres_lifecycle_server_heartbeat_and_college_list(app: Application) {
    let (token, college) = login_platform_admin(&app).await;

    let created = app
        .post("/api/v1/centres")
        .header("Authorization", format!("Bearer {token}"))
        .json(json!({
            "code": "TEST-MAIN",
            "name": "Test Main Centre",
            "type": "college_owned",
            "owner_college_id": college.id,
            "city": "Abuja",
            "country": "NG",
            "capacity": 100
        }))
        .await;
    created.assert_created();
    assert_eq!(created.json()["data"]["status"], "pending");
    assert_eq!(created.json()["data"]["type"], "college_owned");
    assert_eq!(
        created.json()["data"]["authorizations"].as_array().unwrap().len(),
        1
    );
    let centre_id = created.json()["data"]["id"].as_str().unwrap().to_string();

    let approved = app
        .post(format!("/api/v1/centres/{centre_id}/approve"))
        .header("Authorization", format!("Bearer {token}"))
        .json(json!({}))
        .await;
    approved.assert_ok();
    assert_eq!(approved.json()["data"]["status"], "approved");

    let activated = app
        .post(format!("/api/v1/centres/{centre_id}/activate"))
        .header("Authorization", format!("Bearer {token}"))
        .json(json!({}))
        .await;
    activated.assert_ok();
    assert_eq!(activated.json()["data"]["status"], "active");

    let server = app
        .post(format!("/api/v1/centres/{centre_id}/servers"))
        .header("Authorization", format!("Bearer {token}"))
        .json(json!({
            "server_code": "TEST-SRV-01",
            "hostname": "test-srv-01.local",
            "software_version": "0.1.0"
        }))
        .await;
    server.assert_created();
    assert_eq!(server.json()["data"]["status"], "pending");
    let server_id = server.json()["data"]["id"].as_str().unwrap().to_string();
    let client_id = server.json()["data"]["client_id"].as_str().unwrap().to_string();
    let client_secret = server.json()["data"]["client_secret"]
        .as_str()
        .unwrap()
        .to_string();

    let server_active = app
        .post(format!(
            "/api/v1/centres/{centre_id}/servers/{server_id}/activate"
        ))
        .header("Authorization", format!("Bearer {token}"))
        .json(json!({}))
        .await;
    server_active.assert_ok();
    assert_eq!(server_active.json()["data"]["status"], "active");

    let heartbeat = app
        .post(format!(
            "/api/v1/centres/{centre_id}/servers/{server_id}/heartbeat"
        ))
        .header("Authorization", format!("Bearer {token}"))
        .json(json!({
            "client_id": client_id,
            "client_secret": client_secret,
            "sync_status": "healthy",
            "software_version": "0.1.1"
        }))
        .await;
    heartbeat.assert_ok();
    assert!(
        !heartbeat.json()["data"]["last_heartbeat_at"].is_null(),
        "heartbeat should stamp last_heartbeat_at"
    );

    let bad_secret = app
        .post(format!(
            "/api/v1/centres/{centre_id}/servers/{server_id}/heartbeat"
        ))
        .header("Authorization", format!("Bearer {token}"))
        .json(json!({
            "client_id": client_id,
            "client_secret": "wrong-secret",
            "sync_status": "healthy"
        }))
        .await;
    bad_secret.assert_status(401);

    let commercial = app
        .post("/api/v1/centres")
        .header("Authorization", format!("Bearer {token}"))
        .json(json!({
            "code": "TEST-CITY",
            "name": "Test City Centre",
            "type": "commercial",
            "city": "Abuja",
            "capacity": 200
        }))
        .await;
    commercial.assert_created();
    let commercial_id = commercial.json()["data"]["id"].as_str().unwrap().to_string();

    app.post(format!("/api/v1/centres/{commercial_id}/authorize-college"))
        .header("Authorization", format!("Bearer {token}"))
        .json(json!({
            "college_id": college.id,
            "notes": "Test auth"
        }))
        .await
        .assert_ok();

    app.post(format!("/api/v1/centres/{commercial_id}/approve"))
        .header("Authorization", format!("Bearer {token}"))
        .json(json!({}))
        .await
        .assert_ok();

    let for_college = app
        .get(format!("/api/v1/colleges/{}/centres", college.id))
        .header("Authorization", format!("Bearer {token}"))
        .header("X-College-Id", college.id.to_string())
        .await;
    for_college.assert_ok();
    let body = for_college.json();
    let codes: Vec<&str> = body["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["code"].as_str().unwrap())
        .collect();
    assert!(codes.contains(&"TEST-MAIN"));
    assert!(codes.contains(&"TEST-CITY"));
}
