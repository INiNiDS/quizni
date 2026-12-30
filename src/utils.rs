use std::collections::HashSet;
use crate::error::QuizValidationError;
use crate::models::IncomingQuiz;

pub fn check_quiz(quiz: &IncomingQuiz) -> Result<(), QuizValidationError> {
    if quiz.title.is_empty() {
        return Err(QuizValidationError::EmptyQuizTitle);
    } else if quiz.title.chars().count() > 50 {
        return Err(QuizValidationError::QuizTitleTooLong);
    } else if quiz.questions.is_empty() {
        return Err(QuizValidationError::NoQuestions);
    } else if quiz.questions.len() > 50 {
        return Err(QuizValidationError::TooManyQuestions);
    }

    let mut seen_questions = HashSet::new();

    for (question,  in quiz.questions {
        if question.title.is_empty() {
            return Err(QuizValidationError::EmptyQuestionTitle());
        }
    }

    Ok(())
}