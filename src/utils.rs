use crate::error::QuizValidationError;
use crate::models::IncomingQuiz;
use std::collections::HashSet;

pub fn check_quiz(quiz: &IncomingQuiz) -> Result<(), QuizValidationError> {
    if quiz.title.trim().is_empty() {
        return Err(QuizValidationError::EmptyQuizTitle);
    } else if quiz.title.chars().count() > 50 {
        return Err(QuizValidationError::QuizTitleTooLong);
    } else if quiz.questions.is_empty() {
        return Err(QuizValidationError::NoQuestions);
    } else if quiz.questions.len() > 50 {
        return Err(QuizValidationError::TooManyQuestions);
    }

    let mut seen_questions = HashSet::new();

    for (i, question) in quiz.questions.iter().enumerate() {
        let q_title = question.title.trim();
        let id = i + 1;
        if q_title.is_empty() {
            return Err(QuizValidationError::EmptyQuestionTitle(id));
        } else if q_title.chars().count() > 50 {
            return Err(QuizValidationError::QuestionTitleTooLong(id))
        }

        if !seen_questions.insert(q_title.to_lowercase()) {
            return Err(QuizValidationError::DuplicateQuestion(id))
        }

        if question.answers.len() < 2 {
            return Err(QuizValidationError::TooFewAnswers(id))
        } else if question.answers.len() > 15 {
            return Err(QuizValidationError::TooManyAnswers(id))
        }

        let mut seen_answer = HashSet::new();
        let mut correct_count = 0;

        for (ai, answer) in question.answers.iter().enumerate() {
            let ad = ai + 1;
            let atitle = answer.text.trim();
            if atitle.is_empty() {
                return Err(QuizValidationError::EmptyAnswerText(id, ad));
            } else if atitle.chars().count() > 100 {
                return Err(QuizValidationError::AnswerTextTooLong(id, ad))
            }

            if !seen_answer.insert(atitle.to_lowercase()) {
                return Err(QuizValidationError::DuplicateAnswer(id))
            }

            if answer.correct {
                correct_count += 1
            }
        } // AI (answer_index)??

        if correct_count == 0 {
            return Err(QuizValidationError::NoCorrectAnswer(id))
        } else if correct_count > 1 {
            return Err(QuizValidationError::MultipleCorrectAnswers(id))
        }
    }

    Ok(())
}