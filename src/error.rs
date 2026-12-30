use axum::http::StatusCode;
use axum::Json;
use axum::response::{IntoResponse, Response};
use thiserror::Error;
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
    Validation (#[from] QuizValidationError)
}


impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match &self {
            AppError::Validation(err) => (StatusCode::BAD_REQUEST, err.to_string())
        };
        (status, Json(ErrorResponse {error: message})).into_response()
    }
}
