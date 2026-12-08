pub mod models;

use crate::models::{
    Answer, Attempt, IncomingQuiz, IncomingUser, PlayableQuestion, PlayableQuiz, PublicAnswer,
    Question, SubmitAttempt, User,
};
use anyhow::Result;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::{Json, Router};
use chrono::Utc;
use models::Quiz;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::sqlx_macros::migrate;
use sqlx::{Pool, Sqlite};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

struct AppState {
    pool: Pool<Sqlite>,
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    dotenvy::dotenv()?;
    let options = SqliteConnectOptions::new()
        .foreign_keys(true)
        .create_if_missing(true)
        .filename(std::env::var("DATABASE_PATH")?);
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await?;
    migrate!().run(&pool).await?;

    let state = AppState { pool };
    let router = Router::new()
        .route("/quizzes", axum::routing::get(get_quizzes))
        .route("/create_user", axum::routing::post(create_user))
        .route("/get_users", axum::routing::get(get_users))
        .route("/get_questions", axum::routing::get(get_questions))
        .route("/get_answers", axum::routing::get(get_answers))
        .route("/create_quiz", axum::routing::post(create_quiz))
        .route("/quizzes/{id}", axum::routing::get(get_playable_quiz))
        .route("/submit_quiz/{id}", axum::routing::post(submit_quiz_answers))
        .route("/get_attemps", axum::routing::get(get_attempts))
        .with_state(Arc::from(state));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:6769").await?; // 0.0.0.0 for server
    axum::serve(listener, router).await?;
    Ok(())
}

async fn get_quizzes(State(state): State<Arc<AppState>>) -> Result<Json<Vec<Quiz>>, StatusCode> {
    let quizzes = sqlx::query_as("SELECT * FROM quizs")
        .fetch_all(&state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(quizzes))
}

async fn create_user(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<IncomingUser>,
) -> Result<Json<User>, StatusCode> {
    let user = sqlx::query_as("INSERT INTO users (username, clerk_id) VALUES  (?, ?) RETURNING *")
        .bind(payload.username)
        .bind(payload.clerk_id)
        .fetch_one(&state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(user))
}

async fn get_users(State(state): State<Arc<AppState>>) -> Result<Json<Vec<User>>, StatusCode> {
    let quizzes = sqlx::query_as("SELECT * FROM users")
        .fetch_all(&state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(quizzes))
}

async fn create_quiz(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<IncomingQuiz>,
) -> Result<Json<Quiz>, StatusCode> {
    let mut transaction = state
        .pool
        .begin()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let quiz: Quiz = sqlx::query_as("INSERT INTO quizs (title, user_id) VALUES (?,?) RETURNING *")
        .bind(payload.title)
        .bind(payload.user_id)
        .fetch_one(&mut *transaction)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    for question in payload.questions {
        let question_c: Question =
            sqlx::query_as("INSERT INTO questions (title, quiz_id) VALUES (?,?) RETURNING *")
                .bind(question.title)
                .bind(quiz.id)
                .fetch_one(&mut *transaction)
                .await
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        for answer in question.answers {
            sqlx::query("INSERT INTO answers (question_id, text, correct) VALUES (?,?,?)")
                .bind(question_c.id)
                .bind(answer.text)
                .bind(answer.correct)
                .execute(&mut *transaction)
                .await
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        }
    }
    transaction
        .commit()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(quiz))
}

async fn get_questions(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<Question>>, StatusCode> {
    let quizzes = sqlx::query_as("SELECT * FROM questions")
        .fetch_all(&state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(quizzes))
}

async fn get_answers(State(state): State<Arc<AppState>>) -> Result<Json<Vec<Answer>>, StatusCode> {
    let quizzes = sqlx::query_as("SELECT * FROM answers")
        .fetch_all(&state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(quizzes))
}

async fn get_playable_quiz(
    State(state): State<Arc<AppState>>,
    Path(quiz_id): Path<i64>,
) -> Result<Json<PlayableQuiz>, StatusCode> {
    let quiz: Quiz = sqlx::query_as("SELECT * FROM quizs WHERE id = ?")
        .bind(quiz_id)
        .fetch_optional(&state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;
    let questions: Vec<Question> = sqlx::query_as("SELECT * FROM questions WHERE quiz_id = ?")
        .bind(quiz.id)
        .fetch_all(&state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let mut playable_questions = Vec::with_capacity(questions.len());
    let public_answers: Vec<PublicAnswer> = sqlx::query_as("SELECT id, text, question_id FROM answers WHERE question_id IN (SELECT id FROM questions WHERE quiz_id = ?)")
        .bind(quiz.id)
        .fetch_all(&state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let mut hashmap: HashMap<i64, Vec<PublicAnswer>> = HashMap::new();
    for pa in public_answers {
        hashmap.entry(pa.question_id).or_default().push(pa);
    }
    for q in questions {
        let pa = hashmap.remove(&q.id).unwrap_or_default();
        playable_questions.push(PlayableQuestion {
            id: q.id,
            title: q.title,
            answers: pa,
        })
    }
    let playable_quiz = PlayableQuiz {
        id: quiz.id,
        title: quiz.title,
        questions: playable_questions,
    };

    Ok(Json(playable_quiz))
}

async fn submit_quiz_answers(
    Path(quiz_id): Path<i64>,
    State(state): State<Arc<AppState>>,
    Json(payload): Json<SubmitAttempt>,
) -> Result<Json<Attempt>, StatusCode> {
    let mut transaction = state
        .pool
        .begin()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let answers: Vec<Answer> = sqlx::query_as("SELECT * FROM answers WHERE correct = 1 AND question_id IN (SELECT id FROM questions WHERE quiz_id = ?)").bind(quiz_id)
        .fetch_all(&mut *transaction)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let mut correct_answers = HashSet::with_capacity(answers.len());
    for answer in answers {
        correct_answers.insert(answer.id);
    }
    let mut correct_count = 0;
    for user_answer in &payload.answers {
        if correct_answers.contains(&user_answer.answer_id) {
            correct_count += 1;
        }
    }
    let attempt: Attempt = sqlx::query_as("INSERT INTO attempt (quiz_id, user_id, nickname, correct_answers, datetime) VALUES (?, ?, ?, ?, ?) RETURNING *").bind(quiz_id).bind(payload.user_id).bind(payload.nickname).bind(correct_count).bind(Utc::now().timestamp()).fetch_one(&mut *transaction).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    for user_answer in payload.answers {
        sqlx::query(
            "INSERT INTO attempt_answers (answer_id, attempt_id, question_id) VALUES (?, ?, ?)",
        )
        .bind(user_answer.answer_id)
        .bind(attempt.id)
        .bind(user_answer.question_id)
        .execute(&mut *transaction)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    }
    transaction.commit().await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(attempt))
}

async fn get_attempts(State(state): State<Arc<AppState>>) -> Result<Json<Vec<Attempt>>, StatusCode> {
    let attempts = sqlx::query_as("SELECT * FROM attempt")
        .fetch_all(&state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(attempts))
}


// It's working!
