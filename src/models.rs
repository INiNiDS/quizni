use serde::{Deserialize, Serialize};
use sqlx::FromRow;

// Sql
#[derive(FromRow, Serialize, Deserialize, Debug, Clone)]
pub struct User {
    pub id: i64,
    pub username: String,
    pub clerk_id: Option<String>,
}

#[derive(FromRow, Serialize, Deserialize, Debug, Clone)]
pub struct Quiz {
    #[serde(skip_serializing)]
    pub id: i64,
    pub title: String,
    pub user_id: i64,
    pub uuid: String,
}

#[derive(FromRow, Serialize, Deserialize, Debug, Clone)]
pub struct Question {
    pub id: i64,
    pub title: String,
    pub quiz_id: i64,
}

#[derive(FromRow, Serialize, Deserialize, Debug, Clone)]
pub struct Answer {
    pub id: i64,
    pub question_id: i64,
    pub text: String,
    pub correct: bool,
}

#[derive(FromRow, Serialize, Deserialize, Debug, Clone)]
pub struct PublicAnswer {
    pub id: i64,
    pub question_id: i64,
    pub text: String,
}

#[derive(FromRow, Serialize, Deserialize, Debug, Clone)]
pub struct Attempt {
    #[serde(skip_serializing)]
    pub id: i64,
    #[serde(skip_serializing)]
    pub quiz_id: i64,
    pub nickname: String,
    pub user_id: i64,
    pub correct_answers: i64,
    pub datetime: i64,
    pub uuid: String,
}

#[derive(FromRow, Serialize, Deserialize, Debug, Clone)]
pub struct AttemptAnswer {
    pub id: i64,
    pub attempt_id: i64,
    pub answer_id: i64,
    pub question_id: i64,
}

// Incoming

#[derive(Serialize, Deserialize, Debug)]
pub struct IncomingUser {
    pub username: String,
    pub clerk_id: String, // Clerk is so coool.
}

#[derive(Serialize, Deserialize, Debug)]
pub struct IncomingAnswer {
    pub text: String,
    pub correct: bool,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct IncomingQuestion {
    pub title: String,
    pub answers: Vec<IncomingAnswer>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct IncomingQuiz {
    pub questions: Vec<IncomingQuestion>,
    pub title: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct PlayableQuestion {
    // So many questions...
    pub(crate) id: i64,
    pub(crate) title: String,
    pub(crate) answers: Vec<PublicAnswer>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct PlayableQuiz {
    pub(crate) title: String,
    pub(crate) questions: Vec<PlayableQuestion>,
    pub uuid: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct SubmittedAnswer {
    // So many answers...
    pub question_id: i64,
    pub answer_id: i64,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct SubmitAttempt {
    pub nickname: String,
    pub answers: Vec<SubmittedAnswer>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ReviewAnswer {
    pub(crate) id: i64,
    pub(crate) text: String,
    pub(crate) is_correct: bool,
    pub(crate) is_chosen: bool,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ReviewQuestion {
    pub(crate) id: i64,
    pub(crate) title: String,
    pub(crate) answers: Vec<ReviewAnswer>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct AttemptDetails {
    pub attempt_uuid: String,
    pub nickname: String,
    pub score: i64,
    pub question: Vec<ReviewQuestion>,
    pub quiz_uuid: String,
}

#[derive(FromRow, Serialize, Deserialize, Debug)]
pub struct QuizInfo {
    pub uuid: String,
    pub title: String,
    pub author: String,
    pub question_count: i64,
}

#[derive(FromRow, Serialize, Deserialize, Debug)]
pub struct MyAttempt {
    pub uuid: String,
    pub correct_answers: i64,
    pub question_count: i64,
    pub datetime: i64,
    pub quiz_uuid: String,
    pub quiz_title: String,
    pub quiz_author: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ErrorResponse {
    pub(crate) error: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub question: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answer: Option<usize>,
}



