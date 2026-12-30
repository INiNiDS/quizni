pub mod models;
pub mod utils;
pub mod error;

use crate::models::{Answer, Attempt, AttemptAnswer, AttemptDetails, IncomingQuiz, MyAttempt, PlayableQuestion, PlayableQuiz, PublicAnswer, Question, QuizInfo, ReviewAnswer, ReviewQuestion, SubmitAttempt, User};
use anyhow::Result;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::http::header::{AUTHORIZATION, CONTENT_TYPE};
use axum::{Extension, Json, Router};
use chrono::Utc;
use clerk_rs::Clerk;
use clerk_rs::apis::users_api::get_user;
use clerk_rs::validators::authorizer::ClerkJwt;
use clerk_rs::validators::axum::ClerkLayer;
use clerk_rs::validators::jwks::MemoryCacheJwksProvider;
use models::Quiz;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::{Pool, Sqlite, migrate};
use std::collections::{HashMap, HashSet};
use std::env;
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing::{error, info, warn};
use tracing_subscriber::EnvFilter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

struct AppState {
    pool: Pool<Sqlite>,
    clerk: Clerk,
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

    let clerk = Clerk::from_secret_key(env::var("CLERK_SECRET_KEY")?);
    let key_cache = MemoryCacheJwksProvider::new(clerk);

    let clerk = Clerk::from_secret_key(env::var("CLERK_SECRET_KEY")?);

    let options = SqliteConnectOptions::new()
        .foreign_keys(true)
        .create_if_missing(true)
        .filename(env::var("DATABASE_PATH")?);
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await?;
    migrate!().run(&pool).await?;

    let state = AppState { pool, clerk };
    let router = Router::new()
        .route("/quizzes", axum::routing::get(get_quizzes))
        .route("/quizzes/new", axum::routing::post(create_quiz))
        .route("/quizzes/{id}", axum::routing::get(get_playable_quiz))
        .route(
            "/quizzes/{id}/submit_answers",
            axum::routing::post(submit_quiz_answers),
        )
        .route(
            "/quizzes/{id}/leaderboard",
            axum::routing::get(get_leaderboard),
        )
        .route("/attempts/{id}", axum::routing::get(get_detailed_attempt))
        .route("/quizzes/{uuid}/info", axum::routing::get(get_quiz_info))
        .route("/my_attempts/", axum::routing::get(get_my_attempts))
        .layer(ClerkLayer::new(key_cache, None, true))
        .layer(TraceLayer::new_for_http())
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers([AUTHORIZATION, CONTENT_TYPE]),
        )
        .with_state(Arc::from(state));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:6769").await?; // 0.0.0.0 for server
    axum::serve(listener, router).await?;
    Ok(())
}

async fn get_quizzes(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<QuizInfo>>, StatusCode> {
    info!("Trying to get quizzes from db...");
    let quizzes = sqlx::query_as("SELECT quizs.uuid, quizs.title,  users.username AS author, (SELECT COUNT(*) FROM questions  WHERE questions.quiz_id = quizs.id) AS question_count FROM quizs JOIN users ON quizs.user_id = users.id") // OMG it was easy...
        .fetch_all(&state.pool)
        .await
        .map_err(|err| {
            error!("Received Error from sqlx: {err}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    info!("Got quizzes: {}", quizzes.len());
    Ok(Json(quizzes))
}


async fn get_my_attempts(
    State(state): State<Arc<AppState>>,
    Extension(jwt): Extension<ClerkJwt>
) -> Result<Json<Vec<MyAttempt>>, StatusCode> {
    info!("Trying to get attempts from db...");
    let user = get_or_create_user(&state, &jwt.sub).await?;
    let attempts = sqlx::query_as("
        SELECT
            attempt.uuid,
            attempt.correct_answers,
            (SELECT COUNT(*) FROM questions WHERE questions.quiz_id = quizs.id) AS question_count,
            attempt.datetime,
            quizs.uuid AS quiz_uuid,
            quizs.title AS quiz_title,
            users.username AS quiz_author
        FROM attempt
        JOIN quizs ON quizs.id = attempt.quiz_id
        JOIN users ON quizs.user_id = users.id
        WHERE attempt.user_id = ?
        ORDER BY attempt.datetime DESC
")
        .bind(user.id)
        .fetch_all(&state.pool)
        .await
        .map_err(|err| {
            error!("Received Error from sqlx: {err}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    info!("Got my attempts: {}", attempts.len());
    Ok(Json(attempts))
}

async fn create_quiz(
    State(state): State<Arc<AppState>>,
    Extension(jwt): Extension<ClerkJwt>,
    Json(payload): Json<IncomingQuiz>,
) -> Result<Json<Quiz>, StatusCode> {
    let user = get_or_create_user(&state, &jwt.sub).await?;
    info!("Trying to create quiz...");
    let mut transaction = state.pool.begin().await.map_err(|err| {
        error!("Why i'm trying to create unique messages? {err}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    info!("Transaction created");
    let uuid = uuid::Uuid::now_v7().to_string();
    let quiz: Quiz =
        sqlx::query_as("INSERT INTO quizs (title, user_id, uuid) VALUES (?,?, ?) RETURNING *")
            .bind(payload.title)
            .bind(user.id)
            .bind(uuid)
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

async fn get_playable_quiz(
    State(state): State<Arc<AppState>>,
    Path(uuid): Path<String>,
    Extension(jwt): Extension<ClerkJwt>,
) -> Result<Json<PlayableQuiz>, StatusCode> {
    info!("Trying to get playable quiz");
    let user = get_or_create_user(&state, &jwt.sub).await?;
    let quiz: Quiz = sqlx::query_as("SELECT * FROM quizs WHERE uuid = ?")
        .bind(&uuid)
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
    info!("Quiz found, checking usr for first run...");
    if let Some(_) = sqlx::query("SELECT 1 FROM attempt WHERE quiz_id = ? AND user_id = ?")
        .bind(&quiz.id)
        .bind(&user.id)
        .fetch_optional(&state.pool)
        .await
        .map_err(|err| {
            error!("Can't receive attempt: {err}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?
    {
        warn!("Someone tries complete quiz more than one time");
        return Err(StatusCode::CONFLICT);
    };
    info!("User tested, getting questions...");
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
        title: quiz.title,
        questions: playable_questions,
        uuid,
    };
    info!("Quiz created");
    Ok(Json(playable_quiz))
}

// High Complexity TODO wait did i forgot about this?
async fn submit_quiz_answers(
    Path(quiz_uuid): Path<String>,
    State(state): State<Arc<AppState>>,
    Extension(jwt): Extension<ClerkJwt>,
    Json(payload): Json<SubmitAttempt>,
) -> Result<Json<Attempt>, StatusCode> {
    let user = get_or_create_user(&state, &jwt.sub).await?;
    info!("Submitting {} quiz answers for {} quiz", user.id, quiz_uuid);
    let mut transaction = state.pool.begin().await.map_err(|err| {
        error!("Failed to create transaction: {err}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    info!("Transaction got, getting quiz");
    let quiz: Quiz = sqlx::query_as("SELECT * FROM quizs WHERE uuid = ?")
        .bind(quiz_uuid)
        .fetch_optional(&mut *transaction)
        .await
        .map_err(|err| {
            error!("There is error with getting quiz: {err}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?
        .ok_or_else(|| {
            warn!("Someone searching for non-exists quiz");
            StatusCode::NOT_FOUND
        })?;
    info!("Quiz got, testing user...");
    if let Some(_) = sqlx::query("SELECT 1 FROM attempt WHERE quiz_id = ? AND user_id = ?")
        .bind(&quiz.id)
        .bind(&user.id)
        .fetch_optional(&mut *transaction)
        .await
        .map_err(|err| {
            error!("Can't receive attempt: {err}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?
    {
        warn!("Someone tryies complete quiz more than one time");
        return Err(StatusCode::CONFLICT);
    };
    info!("User Test Completed, trying to get answers");
    let answers: Vec<Answer> = sqlx::query_as("SELECT * FROM answers WHERE correct = 1 AND question_id IN (SELECT id FROM questions WHERE quiz_id = ?)").bind(quiz.id)
        .fetch_all(&mut *transaction)
        .await
        .map_err(|err| {
            error!("Failed to get answers for quid {}: {err}", quiz.id);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    info!("Got correct answers, counting user correct answers");
    let mut correct_answers = HashMap::with_capacity(answers.len());
    for answer in answers {
        correct_answers.insert(answer.id, answer.question_id);
    }
    let mut answered_questions: HashSet<i64> = HashSet::with_capacity(payload.answers.len());
    let mut correct_count = 0;
    for user_answer in &payload.answers {
        if !answered_questions.insert(user_answer.question_id) {
            warn!("User {} trying to cheat on quiz {}", user.id, quiz.id);
            return Err(StatusCode::BAD_REQUEST);
        }
        if correct_answers.get(&user_answer.answer_id) == Some(&user_answer.question_id) {
            correct_count += 1
        }
    }
    info!(
        "User {} scored {} on {}, creating attempt in db...",
        user.id, correct_count, quiz.id
    );
    let uuid = uuid::Uuid::now_v7().to_string();
    let attempt: Attempt = sqlx::query_as("INSERT INTO attempt (quiz_id, user_id, nickname, correct_answers, datetime, uuid) VALUES (?, ?, ?, ?, ?, ?) RETURNING *")
        .bind(quiz.id)
        .bind(user.id)
        .bind(payload.nickname)
        .bind(correct_count)
        .bind(Utc::now().timestamp())
        .bind(uuid)
        .fetch_one(&mut *transaction)
        .await
        .map_err(|err| {
            error!("Failed to create attempt for quiz {}: {err}", quiz.id);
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
            quiz.id
        );
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    info!("DB commited");
    Ok(Json(attempt))
}

async fn get_leaderboard(
    State(state): State<Arc<AppState>>,
    Path(quiz_uuid): Path<String>,
) -> Result<Json<Vec<Attempt>>, StatusCode> {
    info!("Trying to get leaderboard for quiz {quiz_uuid}");
    let quiz: Quiz = sqlx::query_as("SELECT * FROM quizs WHERE uuid = ?")
        .bind(quiz_uuid)
        .fetch_optional(&state.pool)
        .await
        .map_err(|err| {
            error!("There is error with getting quiz: {err}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?
        .ok_or_else(|| {
            warn!("Someone searching for non-exists quiz");
            StatusCode::NOT_FOUND
        })?;
    let attempts = sqlx::query_as(
        "SELECT * FROM attempt WHERE quiz_id = ? ORDER BY correct_answers DESC, datetime ASC ",
    )
    .bind(quiz.id)
    .fetch_all(&state.pool)
    .await
    .map_err(|err| {
        error!("Failed getting attempts for quiz {}: {err}", quiz.id);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    info!("Got attempts sorted: {}", attempts.len());
    Ok(Json(attempts))
}

async fn get_detailed_attempt(
    State(state): State<Arc<AppState>>,
    Path(attempt_uuid): Path<String>,
) -> Result<Json<AttemptDetails>, StatusCode> {
    info!("Trying to get detailed attempt");
    let attempt: Attempt = sqlx::query_as("SELECT * FROM attempt WHERE uuid = ?")
        .bind(&attempt_uuid)
        .fetch_optional(&state.pool)
        .await
        .map_err(|err| {
            error!("Failed to get attempt: {err}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?
        .ok_or_else(|| {
            warn!("Can't find attempt");
            StatusCode::NOT_FOUND
        })?;
    info!("Got basic information 'bout attempt, trying to get attempt answers...");
    let attempt_answers: Vec<AttemptAnswer> =
        sqlx::query_as("SELECT * FROM attempt_answers WHERE attempt_id = ?")
            .bind(attempt.id)
            .fetch_all(&state.pool)
            .await
            .map_err(|err| {
                error!("Failed getting answers for {} attempt: {err}", attempt.id);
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
    let mut hashmap: HashMap<i64, Vec<ReviewAnswer>> = HashMap::with_capacity(questions.len());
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
    let quiz: Quiz = sqlx::query_as("SELECT * FROM quizs WHERE id = ?")
        .bind(&attempt.quiz_id)
        .fetch_one(&state.pool)
        .await
        .map_err(|e| {
            error!("Failed to fetch quiz:  {e}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    let details = AttemptDetails {
        attempt_uuid,
        nickname: attempt.nickname,
        score: attempt.correct_answers,
        question: review_questions,
        quiz_uuid: quiz.uuid
    };
    info!("Detailed output created.");
    Ok(Json(details))
}

async fn get_quiz_info(
    State(state): State<Arc<AppState>>,
    Path(uuid): Path<String>,
) -> Result<Json<QuizInfo>, StatusCode> {
    info!("Trying to get quiz info from db...");
    let quiz: QuizInfo = sqlx::query_as("SELECT quizs.uuid, quizs.title, users.username AS author, (SELECT COUNT(*) FROM questions  WHERE questions.quiz_id = quizs.id) AS question_count FROM quizs JOIN users ON quizs.user_id = users.id WHERE quizs.uuid = ?")
        .bind(uuid)
        .fetch_optional(&state.pool)
        .await
        .map_err(|err| {
            error!("Received Error from sqlx: {err}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?
        .ok_or_else(|| {
            warn!("Does not found some quiz that searched");
            StatusCode::NOT_FOUND
        })?;
    info!("Got quiz: {}", quiz.uuid);
    Ok(Json(quiz))
}

async fn get_or_create_user(state: &AppState, clerk_id: &str) -> Result<User, StatusCode> {
    let user = sqlx::query_as("SELECT * FROM users WHERE clerk_id = ? ")
        .bind(&clerk_id)
        .fetch_optional(&state.pool)
        .await
        .map_err(|err| {
            error!("Oops there is problem with getting user: {err}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    if let Some(user) = user {
        Ok(user)
    } else {
        let clerk_user = get_user(&state.clerk.config, clerk_id)
            .await
            .map_err(|err| {
                error!("Oops there is problem while getting user: {err}");
                StatusCode::UNAUTHORIZED
            })?;
        sqlx::query_as("INSERT INTO users (username, clerk_id) VALUES (?, ?) ON CONFLICT (clerk_id) DO UPDATE SET username = excluded.username RETURNING * ")
            .bind(
                clerk_user
                    .username
                    .unwrap_or(clerk_user.first_name.unwrap_or("Player".into())),
            )
            .bind(clerk_id)
            .fetch_one(&state.pool)
            .await
            .map_err(|err| {
                error!("Oops there is problem with creating user: {err}");
                StatusCode::INTERNAL_SERVER_ERROR
            })
    }
}

// It's working!
// Legendary comment
