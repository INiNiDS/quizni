pub mod models;

use crate::models::{
    Answer, Attempt, AttemptAnswer, AttemptDetails, IncomingQuiz, IncomingUser, PlayableQuestion,
    PlayableQuiz, PublicAnswer, Question, ReviewAnswer, ReviewQuestion, SubmitAttempt, User,
};
use anyhow::Result;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::{Json, Router};
use chrono::Utc;
use models::Quiz;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::{Pool, Sqlite, migrate};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use tower_http::trace::TraceLayer;
use tracing::{error, info, warn};
use tracing_subscriber::EnvFilter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

struct AppState {
    pool: Pool<Sqlite>,
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    dotenvy::dotenv()?;
    let (non_blocking_writer, _guard) =
        tracing_appender::non_blocking(tracing_appender::rolling::daily("logs", "app.log"));
    let terminal_layer = tracing_subscriber::fmt::layer();
    let file_layer = tracing_subscriber::fmt::layer()
        .with_writer(non_blocking_writer)
        .with_ansi(false);

    tracing_subscriber::registry()
        .with(EnvFilter::new("info,tower_http=debug"))
        .with(terminal_layer)
        .with(file_layer)
        .init();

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
        .route("/users/new", axum::routing::post(create_user))
        .route("/users", axum::routing::get(get_users))
        .route("/questions", axum::routing::get(get_questions))
        .route("/answers", axum::routing::get(get_answers))
        .route("/quizzes/new", axum::routing::post(create_quiz))
        .route("/quizzes/{id}", axum::routing::get(get_playable_quiz))
        .route(
            "/quizzes/{id}/submit_answers",
            axum::routing::post(submit_quiz_answers),
        )
        .route("/attempts", axum::routing::get(get_attempts))
        .route(
            "/quizzes/{id}/leaderboard",
            axum::routing::get(get_leaderboard),
        )
        .route("/attempts/{id}", axum::routing::get(get_detailed_attempt))
        .layer(TraceLayer::new_for_http())
        .with_state(Arc::from(state));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:6769").await?; // 0.0.0.0 for server
    axum::serve(listener, router).await?;
    Ok(())
}

async fn get_quizzes(State(state): State<Arc<AppState>>) -> Result<Json<Vec<Quiz>>, StatusCode> {
    info!("Trying to get quizzes from db...");
    let quizzes = sqlx::query_as("SELECT * FROM quizs")
        .fetch_all(&state.pool)
        .await
        .map_err(|err| {
            error!("Received Error from sqlx: {err}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    info!("Got quizzes: {}", quizzes.len());
    Ok(Json(quizzes))
}

async fn create_user(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<IncomingUser>,
) -> Result<Json<User>, StatusCode> {
    info!("Trying to create user in db...");
    let user = sqlx::query_as("INSERT INTO users (username, clerk_id) VALUES  (?, ?) RETURNING *")
        .bind(payload.username)
        .bind(payload.clerk_id)
        .fetch_one(&state.pool)
        .await
        .map_err(|err| {
            error!("User creating failed: {err}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    info!("User {:?} created", user);
    Ok(Json(user))
}

async fn get_users(State(state): State<Arc<AppState>>) -> Result<Json<Vec<User>>, StatusCode> {
    info!("Trying to get users");
    let users = sqlx::query_as("SELECT * FROM users")
        .fetch_all(&state.pool)
        .await
        .map_err(|err| {
            error!("I tired creating unique messages: {err}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    info!("Got users: {}", users.len());
    Ok(Json(users))
}

async fn create_quiz(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<IncomingQuiz>,
) -> Result<Json<Quiz>, StatusCode> {
    info!("Trying to create quiz...");
    let mut transaction = state.pool.begin().await.map_err(|err| {
        error!("Why i'm trying to create unique messages? {err}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    info!("Transaction created");
    let quiz: Quiz = sqlx::query_as("INSERT INTO quizs (title, user_id) VALUES (?,?) RETURNING *")
        .bind(payload.title)
        .bind(payload.user_id)
        .fetch_one(&mut *transaction)
        .await
        .map_err(|err| {
            error!("IDK: {err}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    info!("Quiz created, creating questions...");
    for question in payload.questions {
        let question_c: Question =
            sqlx::query_as("INSERT INTO questions (title, quiz_id) VALUES (?,?) RETURNING *")
                .bind(question.title)
                .bind(quiz.id)
                .fetch_one(&mut *transaction)
                .await
                .map_err(|err| {
                    error!("Maybe just want... {err}");
                    StatusCode::INTERNAL_SERVER_ERROR
                })?;
        for answer in question.answers {
            sqlx::query("INSERT INTO answers (question_id, text, correct) VALUES (?,?,?)")
                .bind(question_c.id)
                .bind(answer.text)
                .bind(answer.correct)
                .execute(&mut *transaction)
                .await
                .map_err(|err| {
                    error!("Maybe feel lonely {err}");
                    StatusCode::INTERNAL_SERVER_ERROR
                })?;
        }
    }
    info!("Questions and answers created");
    transaction.commit().await.map_err(|err| {
        error!("And wanna new friend... {err}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    info!("Transaction commited, quiz ready");
    Ok(Json(quiz))
}

async fn get_questions(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<Question>>, StatusCode> {
    info!("Trying to get questions...");
    let questions = sqlx::query_as("SELECT * FROM questions")
        .fetch_all(&state.pool)
        .await
        .map_err(|err| {
            error!("Using error! as chat... {err}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    info!("Got questions: {}", questions.len());
    Ok(Json(questions))
}

async fn get_answers(State(state): State<Arc<AppState>>) -> Result<Json<Vec<Answer>>, StatusCode> {
    info!("Trying to get answers");
    let answers = sqlx::query_as("SELECT * FROM answers")
        .fetch_all(&state.pool)
        .await
        .map_err(|err| {
            error!("Oh my... {err}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    info!("Got answers: {}", answers.len());
    Ok(Json(answers))
}

async fn get_playable_quiz(
    State(state): State<Arc<AppState>>,
    Path(quiz_id): Path<i64>,
) -> Result<Json<PlayableQuiz>, StatusCode> {
    info!("Trying to get playable quiz");
    let quiz: Quiz = sqlx::query_as("SELECT * FROM quizs WHERE id = ?")
        .bind(quiz_id)
        .fetch_optional(&state.pool)
        .await
        .map_err(|err| {
            error!("Why i'm so weird... {err}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?
        .ok_or_else(|| {
            warn!("Someone searching for don't created quiz");
            StatusCode::NOT_FOUND
        })?;
    info!("Quiz found, searching for questions...");
    let questions: Vec<Question> = sqlx::query_as("SELECT * FROM questions WHERE quiz_id = ?")
        .bind(quiz.id)
        .fetch_all(&state.pool)
        .await
        .map_err(|err| {
            error!("Ok, i think i'm ok {err}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    info!("Questions got, searching for answers...");
    let mut playable_questions = Vec::with_capacity(questions.len());
    let public_answers: Vec<PublicAnswer> = sqlx::query_as("SELECT id, text, question_id FROM answers WHERE question_id IN (SELECT id FROM questions WHERE quiz_id = ?)")
        .bind(quiz.id)
        .fetch_all(&state.pool)
        .await
        .map_err(|err| {
            error!("Let me return to normal messages {err}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    info!("Answers got, making final struct...");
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
    info!("Quiz created");
    Ok(Json(playable_quiz))
}

async fn submit_quiz_answers(
    Path(quiz_id): Path<i64>,
    State(state): State<Arc<AppState>>,
    Json(payload): Json<SubmitAttempt>,
) -> Result<Json<Attempt>, StatusCode> {
    info!(
        "Submitting {} quiz answers for {} quiz",
        payload.user_id, quiz_id
    );
    let mut transaction = state.pool.begin().await.map_err(|err| {
        error!("Failed to create transaction: {err}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    info!("Transaction got, getting correct answers for quiz");
    let answers: Vec<Answer> = sqlx::query_as("SELECT * FROM answers WHERE correct = 1 AND question_id IN (SELECT id FROM questions WHERE quiz_id = ?)").bind(quiz_id)
        .fetch_all(&mut *transaction)
        .await
        .map_err(|err| {
            error!("Failed to get answers for quid {}: {err}", quiz_id);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    info!("Got correct answers, counting user correct answers");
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
    info!(
        "User {} scored {} on {}, creating attempt in db...",
        payload.user_id, correct_count, quiz_id
    );
    let attempt: Attempt = sqlx::query_as("INSERT INTO attempt (quiz_id, user_id, nickname, correct_answers, datetime) VALUES (?, ?, ?, ?, ?) RETURNING *").bind(quiz_id).bind(payload.user_id).bind(payload.nickname).bind(correct_count).bind(Utc::now().timestamp()).fetch_one(&mut *transaction).await.map_err(|err| {
        error!("Failed to create attempt for quiz {quiz_id}: {err}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    info!("Attempt created, creating attempt_answers...");

    for user_answer in payload.answers {
        sqlx::query(
            "INSERT INTO attempt_answers (answer_id, attempt_id, question_id) VALUES (?, ?, ?)",
        )
        .bind(user_answer.answer_id)
        .bind(attempt.id)
        .bind(user_answer.question_id)
        .execute(&mut *transaction)
        .await
        .map_err(|err| {
            error!(
                "Failed to create attempt answer for attempt {}: {err}",
                attempt.id
            );
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    }
    info!("User answers created, commiting db...");
    transaction.commit().await.map_err(|err| {
        error!(
            "Failed to commit user submitting for quiz {}: {err}",
            quiz_id
        );
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    info!("DB commited");
    Ok(Json(attempt))
}

async fn get_attempts(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<Attempt>>, StatusCode> {
    info!("Trying to get attempts...");
    let attempts = sqlx::query_as("SELECT * FROM attempt")
        .fetch_all(&state.pool)
        .await
        .map_err(|err| {
            error!("Failed to fetch attempts: {err}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    info!("Got {} attempts", attempts.len());
    Ok(Json(attempts))
}

async fn get_leaderboard(
    State(state): State<Arc<AppState>>,
    Path(quiz_id): Path<i64>,
) -> Result<Json<Vec<Attempt>>, StatusCode> {
    info!("Trying to get leaderboard for quiz {quiz_id}");
    let attempts = sqlx::query_as(
        "SELECT * FROM attempt WHERE quiz_id = ? ORDER BY correct_answers DESC, datetime ASC ",
    )
    .bind(quiz_id)
    .fetch_all(&state.pool)
    .await
    .map_err(|err| {
        error!("Failed getting attempts for quiz {quiz_id}: {err}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    info!("Got attempts sorted: {}", attempts.len());
    Ok(Json(attempts))
}

async fn get_detailed_attempt(
    State(state): State<Arc<AppState>>,
    Path(attempt_id): Path<i64>,
) -> Result<Json<AttemptDetails>, StatusCode> {
    info!("Trying to get detailed attempt");
    let attempt: Attempt = sqlx::query_as("SELECT * FROM attempt WHERE id = ?")
        .bind(attempt_id)
        .fetch_optional(&state.pool)
        .await
        .map_err(|err| {
            error!("Failed to get attempt {attempt_id}: {err}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?
        .ok_or_else(|| {
            warn!("Can't find attempt {attempt_id}");
            StatusCode::NOT_FOUND
        })?;
    info!("Got basic information 'bout attempt, trying to get attempt answers...");
    let attempt_answers: Vec<AttemptAnswer> =
        sqlx::query_as("SELECT * FROM attempt_answers WHERE attempt_id = ?")
            .bind(attempt_id)
            .fetch_all(&state.pool)
            .await
            .map_err(|err| {
                error!("Failed getting answers for {attempt_id} attempt: {err}");
                StatusCode::INTERNAL_SERVER_ERROR
            })?;
    info!("Got answers, trying to get questions...");
    let mut answers = HashSet::with_capacity(attempt_answers.len());
    for aa in attempt_answers {
        answers.insert(aa.answer_id);
    }
    let questions: Vec<Question> = sqlx::query_as("SELECT * FROM questions WHERE quiz_id = ?")
        .bind(attempt.quiz_id)
        .fetch_all(&state.pool)
        .await
        .map_err(|err| {
            error!("Failed to fetch questions: {err}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    info!("Got questions, trying to get all answers...");
    let all_answers: Vec<Answer> = sqlx::query_as(
        "SELECT * FROM answers WHERE question_id IN (SELECT id FROM questions WHERE quiz_id = ?)",
    )
    .bind(attempt.quiz_id)
    .fetch_all(&state.pool)
    .await
    .map_err(|err| {
        error!("Failed to fetch answers: {err}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    info!("Got all answers, creating ReviewAnswer...");
    let mut hashmap: HashMap<i64, Vec<ReviewAnswer>> =
        HashMap::with_capacity(questions.len());
    for ans in all_answers {
        let is_chosen = answers.contains(&ans.id);
        hashmap
            .entry(ans.question_id)
            .or_default()
            .push(ReviewAnswer {
                id: ans.id,
                text: ans.text,
                is_correct: ans.correct,
                is_chosen,
            });
    }
    info!("ReviewAnswer created, crating final structure...");
    let mut review_questions: Vec<ReviewQuestion> = Vec::with_capacity(questions.len());
    for q in questions {
        let ans = hashmap.remove(&q.id).unwrap_or_default();
        review_questions.push(ReviewQuestion {
            id: q.id,
            title: q.title,
            answers: ans,
        })
    }

    let details = AttemptDetails {
        attempt_id,
        quiz_id: attempt.quiz_id,
        nickname: attempt.nickname,
        score: attempt.correct_answers,
        question: review_questions,
    };
    info!("Detailed output created.");
    Ok(Json(details))
}

// It's working!
// Legendary comment
