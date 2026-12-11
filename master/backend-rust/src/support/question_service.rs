use laravel::db::Json;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::str::{Str, Uuid};
use serde_json::Value;

use crate::models::{
    Question, QuestionAnswer, QuestionOption, QuestionTag, User,
};
use crate::support::question_types;

#[derive(Clone, Debug)]
pub struct QuestionInput {
    pub bank_id: Uuid,
    pub department_id: Option<Uuid>,
    pub course_id: Option<Uuid>,
    pub topic_id: Option<Uuid>,
    pub question_type: String,
    pub stem: String,
    pub stem_format: String,
    pub marks: Decimal,
    pub difficulty: String,
    pub explanation: Option<String>,
    pub status: String,
    pub options: Vec<OptionInput>,
    pub answer: Option<Value>,
    pub tags: Vec<String>,
    pub meta: Option<Value>,
}

#[derive(Clone, Debug)]
pub struct OptionInput {
    pub label: Option<String>,
    pub content: String,
    pub sort_order: i16,
    pub is_correct: bool,
}

pub async fn create_question(
    college_id: Uuid,
    author: &User,
    input: QuestionInput,
) -> laravel::Result<Question> {
    let id = laravel::str::uuid7();
    let question = create!(Question {
        id,
        college_id,
        bank_id: input.bank_id,
        department_id: input.department_id,
        course_id: input.course_id,
        topic_id: input.topic_id,
        root_question_id: Some(id),
        author_user_id: Some(author.id),
        reviewed_by: None::<i64>,
        question_type: input.question_type.clone(),
        stem: input.stem.clone(),
        stem_format: input.stem_format.clone(),
        marks: input.marks.clone(),
        difficulty: input.difficulty.clone(),
        explanation: input.explanation.clone(),
        status: input.status.clone(),
        version: 1i32,
        is_latest: true,
        is_locked: false,
        reviewed_at: None::<laravel::time::Timestamp>,
        meta: input.meta.clone().map(Json),
    })
    .await?;

    sync_options_and_answer(&question, &input).await?;
    sync_tags(college_id, &question, &input.tags).await?;

    load_question(question.id).await
}

pub async fn update_question(
    mut question: Question,
    actor: &User,
    input: QuestionInput,
) -> laravel::Result<Result<Question, &'static str>> {
    if question.is_locked {
        return Ok(Err(
            "Locked questions cannot be modified. Create a new version instead.",
        ));
    }
    if !question.is_latest {
        return Ok(Err(
            "Only the latest version can be edited. Open the latest version instead.",
        ));
    }

    if question.status == "approved" {
        return Ok(Ok(create_version(question, actor, input).await?));
    }

    update!(question {
        bank_id: input.bank_id,
        department_id: input.department_id,
        course_id: input.course_id,
        topic_id: input.topic_id,
        question_type: input.question_type.clone(),
        stem: input.stem.clone(),
        stem_format: input.stem_format.clone(),
        marks: input.marks.clone(),
        difficulty: input.difficulty.clone(),
        explanation: input.explanation.clone(),
        status: input.status.clone(),
        meta: input.meta.clone().map(Json),
    })
    .await?;

    QuestionOption::query()
        .filter(QuestionOption::question_id.eq(question.id))
        .delete()
        .await?;
    QuestionAnswer::query()
        .filter(QuestionAnswer::question_id.eq(question.id))
        .delete()
        .await?;

    let refreshed = Question::find(question.id).await?.expect("question exists");
    sync_options_and_answer(&refreshed, &input).await?;
    sync_tags(question.college_id, &refreshed, &input.tags).await?;

    Ok(Ok(load_question(question.id).await?))
}

async fn create_version(
    previous: Question,
    actor: &User,
    input: QuestionInput,
) -> laravel::Result<Question> {
    let root_id = previous.root_question_id.unwrap_or(previous.id);

    let max_version = Question::query()
        .filter(
            Question::root_question_id
                .eq(root_id)
                | Question::id.eq(root_id),
        )
        .order_by(Question::version.desc())
        .first()
        .await?
        .map(|q| q.version)
        .unwrap_or(previous.version);

    update!(Question::query().filter(
        Question::root_question_id
            .eq(root_id)
            | Question::id.eq(root_id)
    ) {
        is_latest: false,
    })
    .await?;

    let id = laravel::str::uuid7();
    let question = create!(Question {
        id,
        college_id: previous.college_id,
        bank_id: input.bank_id,
        department_id: input.department_id,
        course_id: input.course_id,
        topic_id: input.topic_id,
        root_question_id: Some(root_id),
        author_user_id: Some(actor.id),
        reviewed_by: None::<i64>,
        question_type: input.question_type.clone(),
        stem: input.stem.clone(),
        stem_format: input.stem_format.clone(),
        marks: input.marks.clone(),
        difficulty: input.difficulty.clone(),
        explanation: input.explanation.clone(),
        status: if input.status.is_empty() {
            "draft".to_string()
        } else {
            input.status.clone()
        },
        version: max_version + 1,
        is_latest: true,
        is_locked: false,
        reviewed_at: None::<laravel::time::Timestamp>,
        meta: input.meta.clone().map(Json),
    })
    .await?;

    sync_options_and_answer(&question, &input).await?;
    sync_tags(previous.college_id, &question, &input.tags).await?;

    load_question(question.id).await
}

async fn sync_options_and_answer(question: &Question, input: &QuestionInput) -> laravel::Result<()> {
    if question_types::uses_options(&input.question_type) {
        for (index, option) in input.options.iter().enumerate() {
            let label = option.label.clone().unwrap_or_else(|| {
                char::from_u32(('A' as u32) + index as u32)
                    .unwrap_or('A')
                    .to_string()
            });
            create!(QuestionOption {
                id: laravel::str::uuid7(),
                question_id: question.id,
                label: Some(label),
                content: option.content.clone(),
                sort_order: option.sort_order,
                is_correct: option.is_correct,
            })
            .await?;
        }
    }

    if question_types::uses_answer_payload(&input.question_type) {
        if let Some(payload) = &input.answer {
            create!(QuestionAnswer {
                id: laravel::str::uuid7(),
                question_id: question.id,
                payload: Json(payload.clone()),
            })
            .await?;
        }
    } else if matches!(input.question_type.as_str(), "mathematical" | "image") {
        if let Some(payload) = &input.answer {
            create!(QuestionAnswer {
                id: laravel::str::uuid7(),
                question_id: question.id,
                payload: Json(payload.clone()),
            })
            .await?;
        }
    }

    Ok(())
}

async fn sync_tags(college_id: Uuid, question: &Question, tags: &[String]) -> laravel::Result<()> {
    let mut ids = Vec::new();
    for name in tags {
        let name = name.trim();
        if name.is_empty() {
            continue;
        }
        let slug = name.slug();
        let existing = QuestionTag::query()
            .filter(QuestionTag::college_id.eq(college_id))
            .filter(QuestionTag::slug.eq(slug.clone()))
            .first()
            .await?;
        let tag = match existing {
            Some(tag) => tag,
            None => {
                create!(QuestionTag {
                    id: laravel::str::uuid7(),
                    college_id,
                    name: name.to_string(),
                    slug,
                })
                .await?
            }
        };
        ids.push(tag.id);
    }
    question.tags().sync(ids).await?;
    Ok(())
}

pub async fn load_question(id: Uuid) -> laravel::Result<Question> {
    Ok(Question::query()
        .filter(Question::id.eq(id))
        .with((
            Question::bank,
            Question::course,
            Question::topic,
            Question::options,
            Question::answer,
            Question::media,
            Question::tags,
        ))
        .first()
        .await?
        .expect("question exists"))
}

pub fn parse_marks(value: Option<f64>) -> Decimal {
    let n = value.unwrap_or(1.0);
    format!("{n:.2}").parse::<Decimal>().unwrap_or_else(|_| "1.00".parse().unwrap())
}
