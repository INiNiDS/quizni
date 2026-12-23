import {useEffect, useState} from "react";
import {Link, useNavigate, useParams} from "react-router";
import {useAuth, useUser} from "@clerk/react";

function PlayQuizPage({isSidebarOpen}) {
    const [quiz, setQuiz] = useState(null)
    const [author, setAuthor] = useState(null)
    const [error, setError] = useState(null)
    const [loading, setLoading] = useState(true)
    const [alreadyCompleted, setAlreadyCompleted] = useState(false)
    const [notExisted, setNotExisted] = useState(false)
    const {uuid} = useParams();
    const [selectedAnswers, setSelectedAnswers] = useState({});
    const [submitting, setSubmitting] = useState(false);
    const [submitError, setSubmitError] = useState(null);
    const {getToken} = useAuth();
    const {user} = useUser();
    const navigate = useNavigate();

    useEffect(() => {
        async function fetchQuiz() {
            try {
                const token = await getToken();
                const response = await fetch(`${import.meta.env.VITE_API_URL}/quizzes/${uuid}`, {
                    headers: {
                        Authorization: "Bearer " + token
                    }
                });
                if (!response.ok) {
                    if (response.status === 404) {
                        setNotExisted(true)
                        return;
                    } else if (response.status === 409) {
                        setAlreadyCompleted(true)
                        return;
                    } else {
                        throw new Error(`Couldn't get quiz: ${response.status}`);
                    }
                }
                setQuiz(await response.json());

                const response_info = await fetch(`${import.meta.env.VITE_API_URL}/quizzes/${uuid}/info`, {
                    headers: {
                        Authorization: "Bearer " + token
                    }
                });
                if (!response_info.ok) {
                    if (response_info.status === 404) {
                        setNotExisted(true)
                        return;
                    } else if (response_info.status === 409) {
                        setAlreadyCompleted(true)
                        return;
                    } else {
                        throw new Error(`Couldn't get quiz info: ${response_info.status}`);
                    }
                }
                setAuthor((await response_info.json()).author);
            } catch (err) {
                setError(err.message);
            } finally {
                setLoading(false);
            }
        }

        fetchQuiz();
    }, [uuid]);
    if (loading) {
        return <div className="flex h-screen items-center justify-center">
            <div className="h-8 w-8 animate-spin rounded-full border-4 border-gray-300 border-t-blue-500"/>
        </div>
    }
    if (error) {
        return <div className="flex flex-1 items-center justify-center px-4">
            <div
                className="flex w-full max-w-2xl flex-col items-center justify-center gap-4 rounded-2xl border border-[#03073D] bg-[#15194A] px-6 py-12 text-center text-white sm:px-12 sm:py-16">
                <h1 className="text-3xl font-bold sm:text-4xl md:text-5xl">
                    Oops, there is a problem
                </h1>
                <p className="text-base text-white/90 sm:text-lg">{error}</p>
                <p className="text-sm text-white/70 sm:text-base">
                    Please contact{" "}
                    <a href="mailto:ininids@ininids.in.rs" className="underline hover:text-white">
                        ininids@ininids.in.rs
                    </a>{" "}
                    for more information
                </p>
            </div>
        </div>
    }
    if (notExisted) {
        return <div className="flex flex-1 items-center justify-center px-4">
            <div
                className="flex w-full max-w-2xl flex-col items-center justify-center gap-4 rounded-2xl border border-[#03073D] bg-[#15194A] px-6 py-12 text-center text-white sm:px-12 sm:py-16">
                <h1 className="text-3xl font-bold sm:text-4xl md:text-5xl">
                    Oops, there is a problem
                </h1>
                <p className="text-base text-white/90 sm:text-lg">Quiz can't be found</p>
                <Link to={`/`}
                      className={"flex h-10 w-full items-center justify-center bg-[#0F1444] font-semibold text-white transition hover:bg-[#131B73] rounded-xl"}>Go
                    to home</Link>
                <p className="text-sm text-white/70 sm:text-base">
                    Please contact{" "}
                    <a href="mailto:ininids@ininids.in.rs" className="underline hover:text-white">
                        ininids@ininids.in.rs
                    </a>{" "}
                    for more information
                </p>
            </div>
        </div>
    }
    if (alreadyCompleted) {
        return <div className="flex flex-1 items-center justify-center px-4">
            <div
                className="flex w-full max-w-2xl flex-col items-center justify-center gap-4 rounded-2xl border border-[#03073D] bg-[#15194A] px-6 py-12 text-center text-white sm:px-12 sm:py-16">
                <h1 className="text-3xl font-bold sm:text-4xl md:text-5xl">
                    You completed that quiz!
                </h1>
                <Link to={`/quiz/${uuid}/leaderboard`}
                      className={"flex h-10 w-full items-center justify-center bg-[#131B73]/20 font-semibold text-white backdrop-blur-md shadow-[0_4px_16px_rgba(0,0,0,0.25),inset_0_1px_0_rgba(255,255,255,0.15)] transition hover:bg-[#131B73]/30 rounded-xl"}>Leaderboard</Link>
                <Link to={`/`}
                      className={"flex h-10 w-full items-center justify-center bg-[#0F1444] font-semibold text-white transition hover:bg-[#131B73] rounded-xl"}>Go
                    to home</Link>
            </div>
        </div>
    }

    const handleSubmit = async () => {
        if (!submitting) {
            if (Object.keys(selectedAnswers).length === quiz.questions.length) {
                const answers = Object.entries(selectedAnswers).map(([question_id, answer_id]) => {
                    return {question_id: Number(question_id), answer_id: answer_id}
                })
                const nickname = user?.username || "Player" // basically it should take username from clerk, as in settings it set like you need username in registration always
                setSubmitError(null)
                setSubmitting(true)
                try {
                    const token = await getToken();
                    const response = await fetch(`${import.meta.env.VITE_API_URL}/quizzes/${uuid}/submit_answers`, {
                        headers: {
                            Authorization: "Bearer " + token, "Content-Type": "application/json",
                        }, method: "POST", body: JSON.stringify({nickname, answers})
                    })
                    if (response.status === 409) {
                        setAlreadyCompleted(true)
                    }
                    if (!response.ok) {
                        throw new Error(`Something went wrong: ${response.status}`)
                    }
                    const attempt = await response.json()
                    navigate(`/attempt/${attempt.uuid}`)
                } catch (error) {
                    setSubmitError(error.message)
                } finally {
                    setSubmitting(false)
                }
            } else {
                setSubmitError("Answer on all questions.");
                return;
            }
        }
    }
    return <div>
        <div className={"relative mx-auto w-fit"}>
            <h2 className={"text-white text-center text-xl md:text-2xl"}>{quiz.title}</h2>
            <div
                className={"-mt-0.5 flex -rotate-3 items-baseline justify-end gap-1 whitespace-nowrap font-tektur md:absolute md:left-full md:top-full md:-mt-3 md:ml-1 md:origin-left md:-rotate-6 md:justify-start"}>
                <h2 className={"text-sm text-white/60  md:text-base"}>by</h2>
                <h2 className={"text-base font-bold md:text-xl "}> {author}</h2>
            </div>
        </div>
        <div className={"flex flex-1 items-center justify-center p-4 flex-col gap-6 max-w-4xl w-full mx-auto"}>
            {quiz.questions.map(question => {
                return <div
                    className={"flex w-full flex-col items-center justify-center gap-4 rounded-2xl  border-[#03073D] bg-[#15194A] px-6 py-12 text-center text-white sm:px-12 sm:py-16 border"}
                    key={question.id}>
                    <p className={"text-base sm:text-lg"}>{question.title}</p>
                    <div className={`grid gap-4 w-full mx-auto grid-cols-1  lg:grid-cols-2`}>
                        {question.answers.map(answer => {
                            const isSelected = selectedAnswers[question.id] === answer.id;
                            return <button type={"button"}
                                           className={`${isSelected ? " bg-[#0E4A0D]/20 font-semibold backdrop-blur-md shadow-[0_4px_16px_rgba(0,0,0,0.25),inset_0_1px_0_rgba(255,255,255,0.15)] transition hover:bg-[#131B73]/30 " : " py-3 px-4i bg-[#0F1444] font-semibold  transition hover:bg-[#131B73] cursor-pointer"} flex min-h-12 w-full items-center justify-center rounded-xl text-white last:odd:col-span-2`}
                                           key={answer.id} onClick={() => {
                                setSelectedAnswers(prev => (
                                    {
                                        ...prev, [question.id]: answer.id
                                    }
                                ))
                            }}>
                                {answer.text}
                            </button>
                        })}
                    </div>
                </div>
            })}
        </div>
        <button
            className={"flex min-h-12 py-3 px-4 w-52 items-center justify-center bg-[#0F1444] font-semibold text-white transition hover:bg-[#131B73] rounded-xl cursor-pointer mx-auto"}
            onClick={handleSubmit}>
            Submit
        </button>
        {submitError != null && <div className="flex flex-1 items-center justify-center px-4 mt-6">
            <div
                className="flex w-full max-w-2xl flex-col items-center justify-center gap-4 rounded-2xl border border-[#03073D] bg-[#15194A] px-6 py-12 text-center text-white sm:px-12 sm:py-16">
                <h1 className="text-3xl font-bold sm:text-4xl md:text-5xl">
                    Oops, there is a problem
                </h1>
                <p className="text-base text-white/90 sm:text-lg">{submitError}</p>
                <p className="text-sm text-white/70 sm:text-base">
                    Please contact{" "}
                    <a href="mailto:ininids@ininids.in.rs" className="underline hover:text-white">
                        ininids@ininids.in.rs
                    </a>{" "}
                    for more information
                </p>
            </div>
        </div>}
    </div>
}

export default PlayQuizPage;