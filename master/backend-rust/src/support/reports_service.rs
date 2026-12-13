//! Phase 19 — institutional report aggregates from `examination_results`.

use laravel::numeric::Decimal;
use laravel::str::Uuid;
use serde_json::{json, Value};
use std::collections::HashMap;

use crate::models::{Course, Department, Examination, ExaminationCentre, ExaminationResult, Faculty};

pub const DEFAULT_PASS_PERCENT: f64 = 40.0;

fn f64_of(d: &Decimal) -> f64 {
    d.to_string().parse().unwrap_or(0.0)
}

pub fn is_pass(percentage: &Option<Decimal>, threshold: f64) -> bool {
    percentage
        .as_ref()
        .map(|p| f64_of(p) >= threshold)
        .unwrap_or(false)
}

pub async fn load_results(
    college_id: Uuid,
    examination_id: Option<Uuid>,
    status: Option<&str>,
) -> laravel::Result<Vec<ExaminationResult>> {
    let mut query = ExaminationResult::query()
        .filter(ExaminationResult::college_id.eq(college_id))
        .order_by(ExaminationResult::scored_at.desc());
    if let Some(examination_id) = examination_id {
        query = query.filter(ExaminationResult::examination_id.eq(examination_id));
    }
    if let Some(status) = status.map(str::trim).filter(|s| !s.is_empty()) {
        query = query.filter(ExaminationResult::status.eq(status.to_string()));
    }
    Ok(query.get().await?)
}

fn bucket_totals(rows: &[&ExaminationResult], threshold: f64) -> Value {
    let mut sum_pct = 0.0;
    let mut pct_n = 0u64;
    let mut pass = 0u64;
    let mut fail = 0u64;
    let mut provisional = 0u64;
    let mut approved = 0u64;
    let mut published = 0u64;
    for row in rows {
        match row.status.as_str() {
            "published" => published += 1,
            "approved" => approved += 1,
            _ => provisional += 1,
        }
        if let Some(p) = row.percentage.as_ref() {
            sum_pct += f64_of(p);
            pct_n += 1;
        }
        if is_pass(&row.percentage, threshold) {
            pass += 1;
        } else {
            fail += 1;
        }
    }
    let total = rows.len() as u64;
    let avg = if pct_n > 0 {
        Some((sum_pct / pct_n as f64 * 100.0).round() / 100.0)
    } else {
        None
    };
    let pass_rate = if total > 0 {
        Some(((pass as f64 / total as f64) * 10000.0).round() / 100.0)
    } else {
        None
    };
    json!({
        "total": total,
        "pass": pass,
        "fail": fail,
        "pass_rate": pass_rate,
        "average_percentage": avg,
        "provisional": provisional,
        "approved": approved,
        "published": published,
        "pass_threshold": threshold,
    })
}

pub async fn summary(
    college_id: Uuid,
    examination_id: Option<Uuid>,
    status: Option<&str>,
    group_by: &str,
    threshold: f64,
) -> laravel::Result<Value> {
    let rows = load_results(college_id, examination_id, status).await?;
    let refs: Vec<&ExaminationResult> = rows.iter().collect();
    let overall = bucket_totals(&refs, threshold);

    let exam_ids: Vec<Uuid> = rows
        .iter()
        .map(|r| r.examination_id)
        .collect::<std::collections::HashSet<_>>()
        .into_iter()
        .collect();
    let mut exams: HashMap<Uuid, Examination> = HashMap::new();
    if !exam_ids.is_empty() {
        for exam in Examination::query()
            .filter(Examination::college_id.eq(college_id))
            .filter(Examination::id.is_in(exam_ids.clone()))
            .get()
            .await?
        {
            exams.insert(exam.id, exam);
        }
    }

    let groups = match group_by {
        "course" => group_by_course(college_id, &rows, &exams, threshold).await?,
        "department" => group_by_department(college_id, &rows, &exams, threshold).await?,
        "centre" => group_by_centre(&rows, threshold).await?,
        _ => group_by_exam(&rows, &exams, threshold),
    };

    Ok(json!({
        "overall": overall,
        "group_by": if matches!(group_by, "course" | "department" | "centre") {
            group_by
        } else {
            "exam"
        },
        "groups": groups,
    }))
}

fn group_by_exam(
    rows: &[ExaminationResult],
    exams: &HashMap<Uuid, Examination>,
    threshold: f64,
) -> Vec<Value> {
    let mut map: HashMap<Uuid, Vec<&ExaminationResult>> = HashMap::new();
    for row in rows {
        map.entry(row.examination_id).or_default().push(row);
    }
    let mut out = Vec::new();
    for (id, bucket) in map {
        let title = exams
            .get(&id)
            .map(|e| e.title.clone())
            .unwrap_or_else(|| id.to_string());
        let mut totals = bucket_totals(&bucket, threshold);
        if let Some(obj) = totals.as_object_mut() {
            obj.insert("key".into(), json!(id));
            obj.insert("label".into(), json!(title));
        }
        out.push(totals);
    }
    out.sort_by(|a, b| {
        b.get("total")
            .and_then(|v| v.as_u64())
            .cmp(&a.get("total").and_then(|v| v.as_u64()))
    });
    out
}

async fn group_by_course(
    college_id: Uuid,
    rows: &[ExaminationResult],
    exams: &HashMap<Uuid, Examination>,
    threshold: f64,
) -> laravel::Result<Vec<Value>> {
    let course_ids: Vec<Uuid> = exams
        .values()
        .filter_map(|e| e.course_id)
        .collect::<std::collections::HashSet<_>>()
        .into_iter()
        .collect();
    let mut courses: HashMap<Uuid, Course> = HashMap::new();
    if !course_ids.is_empty() {
        for c in Course::query()
            .filter(Course::college_id.eq(college_id))
            .filter(Course::id.is_in(course_ids))
            .get()
            .await?
        {
            courses.insert(c.id, c);
        }
    }
    let mut map: HashMap<Option<Uuid>, Vec<&ExaminationResult>> = HashMap::new();
    for row in rows {
        let course_id = exams.get(&row.examination_id).and_then(|e| e.course_id);
        map.entry(course_id).or_default().push(row);
    }
    let mut out = Vec::new();
    for (id, bucket) in map {
        let label = id
            .and_then(|cid| courses.get(&cid))
            .map(|c| format!("{} — {}", c.code, c.name))
            .unwrap_or_else(|| "Unassigned course".into());
        let mut totals = bucket_totals(&bucket, threshold);
        if let Some(obj) = totals.as_object_mut() {
            obj.insert("key".into(), json!(id));
            obj.insert("label".into(), json!(label));
        }
        out.push(totals);
    }
    out.sort_by(|a, b| {
        b.get("total")
            .and_then(|v| v.as_u64())
            .cmp(&a.get("total").and_then(|v| v.as_u64()))
    });
    Ok(out)
}

async fn group_by_department(
    college_id: Uuid,
    rows: &[ExaminationResult],
    exams: &HashMap<Uuid, Examination>,
    threshold: f64,
) -> laravel::Result<Vec<Value>> {
    let dept_ids: Vec<Uuid> = exams
        .values()
        .filter_map(|e| e.department_id)
        .collect::<std::collections::HashSet<_>>()
        .into_iter()
        .collect();
    let mut depts: HashMap<Uuid, Department> = HashMap::new();
    let mut faculties: HashMap<Uuid, Faculty> = HashMap::new();
    if !dept_ids.is_empty() {
        for d in Department::query()
            .filter(Department::college_id.eq(college_id))
            .filter(Department::id.is_in(dept_ids.clone()))
            .get()
            .await?
        {
            depts.insert(d.id, d);
        }
        let faculty_ids: Vec<Uuid> = depts
            .values()
            .filter_map(|d| d.faculty_id)
            .collect::<std::collections::HashSet<_>>()
            .into_iter()
            .collect();
        if !faculty_ids.is_empty() {
            for f in Faculty::query()
                .filter(Faculty::college_id.eq(college_id))
                .filter(Faculty::id.is_in(faculty_ids))
                .get()
                .await?
            {
                faculties.insert(f.id, f);
            }
        }
    }
    let mut map: HashMap<Option<Uuid>, Vec<&ExaminationResult>> = HashMap::new();
    for row in rows {
        let dept_id = exams.get(&row.examination_id).and_then(|e| e.department_id);
        map.entry(dept_id).or_default().push(row);
    }
    let mut out = Vec::new();
    for (id, bucket) in map {
        let label = id
            .and_then(|did| depts.get(&did))
            .map(|d| {
                let fac = d
                    .faculty_id
                    .and_then(|fid| faculties.get(&fid))
                    .map(|f| f.name.as_str())
                    .unwrap_or("");
                if fac.is_empty() {
                    format!("{} — {}", d.code, d.name)
                } else {
                    format!("{} — {} ({})", d.code, d.name, fac)
                }
            })
            .unwrap_or_else(|| "Unassigned department".into());
        let mut totals = bucket_totals(&bucket, threshold);
        if let Some(obj) = totals.as_object_mut() {
            obj.insert("key".into(), json!(id));
            obj.insert("label".into(), json!(label));
        }
        out.push(totals);
    }
    out.sort_by(|a, b| {
        b.get("total")
            .and_then(|v| v.as_u64())
            .cmp(&a.get("total").and_then(|v| v.as_u64()))
    });
    Ok(out)
}

async fn group_by_centre(
    rows: &[ExaminationResult],
    threshold: f64,
) -> laravel::Result<Vec<Value>> {
    let centre_ids: Vec<Uuid> = rows
        .iter()
        .filter_map(|r| r.centre_id)
        .collect::<std::collections::HashSet<_>>()
        .into_iter()
        .collect();
    let mut centres: HashMap<Uuid, ExaminationCentre> = HashMap::new();
    if !centre_ids.is_empty() {
        for c in ExaminationCentre::query()
            .filter(ExaminationCentre::id.is_in(centre_ids))
            .get()
            .await?
        {
            centres.insert(c.id, c);
        }
    }
    let mut map: HashMap<Option<Uuid>, Vec<&ExaminationResult>> = HashMap::new();
    for row in rows {
        map.entry(row.centre_id).or_default().push(row);
    }
    let mut out = Vec::new();
    for (id, bucket) in map {
        let label = id
            .and_then(|cid| centres.get(&cid))
            .map(|c| format!("{} — {}", c.code, c.name))
            .unwrap_or_else(|| "Unknown centre".into());
        let mut totals = bucket_totals(&bucket, threshold);
        if let Some(obj) = totals.as_object_mut() {
            obj.insert("key".into(), json!(id));
            obj.insert("label".into(), json!(label));
        }
        out.push(totals);
    }
    out.sort_by(|a, b| {
        b.get("total")
            .and_then(|v| v.as_u64())
            .cmp(&a.get("total").and_then(|v| v.as_u64()))
    });
    Ok(out)
}

pub fn results_csv_headers() -> Vec<&'static str> {
    vec![
        "candidate_number",
        "candidate_name",
        "examination_id",
        "examination_title",
        "raw_score",
        "total_marks",
        "percentage",
        "pass",
        "status",
        "centre_id",
        "scored_at",
        "package_id",
    ]
}

pub fn result_csv_row(
    row: &ExaminationResult,
    exam_title: Option<&str>,
    threshold: f64,
) -> Vec<String> {
    vec![
        row.candidate_number.clone(),
        row.candidate_name.clone().unwrap_or_default(),
        row.examination_id.to_string(),
        exam_title.unwrap_or("").to_string(),
        row.raw_score.to_string(),
        row.total_marks.to_string(),
        row.percentage
            .as_ref()
            .map(|p| p.to_string())
            .unwrap_or_default(),
        if is_pass(&row.percentage, threshold) {
            "yes".into()
        } else {
            "no".into()
        },
        row.status.clone(),
        row.centre_id
            .map(|id| id.to_string())
            .unwrap_or_default(),
        row.scored_at.to_string(),
        row.package_id.to_string(),
    ]
}
