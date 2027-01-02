use axum::http::StatusCode;
use axum::Json;
use axum::response::{IntoResponse, Response};
use clerk_rs::apis::Error;
use clerk_rs::apis::users_api::GetUserError;
use thiserror::Error;
use tracing::warn;
use crate::models::ErrorResponse;

#[derive(Error, Debug)]
pub enum QuizValidationError {
    #[error("Quiz title cannot be empty")]
    EmptyQuizTitle,
    #[error("Quiz title cannot exceed 50 characters")]
    QuizTitleTooLong,
    #[error("Quiz must have at least 1 question")]
    NoQuestions,
    #[error("Quiz cannot have more than 50 questions")]
    TooManyQuestions,
    #[error("Duplicate question title at question #{0}")]
    DuplicateQuestion(usize),
    #[error("Question #{0} title cannot be empty")]
    EmptyQuestionTitle(usize),
    #[error("Question #{0} title cannot exceed 50 characters")]
    QuestionTitleTooLong(usize),
    #[error("Question #{0} must have at least 2 answers")]
    TooFewAnswers(usize),
    #[error("Question #{0} cannot have more than 15 answers")]
    TooManyAnswers(usize),
    #[error("Question #{0}, answer #{1} cannot be empty")]
    EmptyAnswerText(usize, usize),
    #[error("Question #{0}, answer #{1} cannot exceed 100 characters")]
    AnswerTextTooLong(usize, usize),
    #[error("Question #{0} has duplicate answers")]
    DuplicateAnswer(usize),
    #[error("Question #{0} must have a correct answer")]
    NoCorrectAnswer(usize),
    #[error("Question #{0} can only have one correct answer")]
    MultipleCorrectAnswers(usize),
}

#[derive(Error, Debug)]
pub enum AppError {
    #[error(transparent)]
    Validation (#[from] QuizValidationError),

    #[error(transparent)]
    Database(#[from] sqlx::Error),

    #[error("{0}")]
    Conflict(String),

    #[error("{0}")]
    NotFound(String),

    #[error("Clerk API Error: {0}")]
    User(String),

    #[error("{0}")]
    Cheating(String)
}

impl<T: std::fmt::Debug> From<clerk_rs::apis::Error<T>> for AppError {
    fn from(err: Error<T>) -> Self {
        if let Error::ResponseError(ref resp) = err {
            if resp.status.as_u16() == 404 {
                return AppError::NotFound("User not found".to_string());
            }
        }

        AppError::User(format!("{err:?}"))
    }
}


impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match &self {
            AppError::Validation(err) => (StatusCode::BAD_REQUEST, err.to_string()),
            AppError::Database(err) => {
                tracing::error!("DB error: {:?}", err);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Something went wrong, please try again later or contact".to_string(),
                )
            }
            AppError::Conflict(msg) => {
                warn!("Someone tries something weird. You have one unread! {msg}");
                (
                    StatusCode::CONFLICT,
                    msg.clone()
                )
            }
            AppError::NotFound(msg) => {
                warn!("Someone searching something weird. You have one unread! {msg}");
                (
                    StatusCode::CONFLICT,
                    msg.clone()
                )
            }
            AppError::User(err) => {
                tracing::error!("User error: {:?}", err);
                (
                    StatusCode::BAD_GATEWAY,
                    "Authentication error, please contact for help".to_string(),
                )
            }
            AppError::Cheating(msg) => {
                tracing::error!("Oh my cheating: {:?}", msg);
                (
                    StatusCode::BAD_GATEWAY,
                    msg.to_string(),
                )
            }
        };
        (status, Json(ErrorResponse {error: message})).into_response()
    }
}
