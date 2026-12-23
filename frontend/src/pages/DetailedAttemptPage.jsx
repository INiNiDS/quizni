import {Link, useParams} from "react-router";
import {useEffect, useState} from "react";
import {useAuth, useUser} from "@clerk/react";

function DetailedAttemptPage() {
    const {uuid} = useParams();
    const [attemptDetails, setAttemptDetails] = useState(null)
    const [quiz, setQuiz] = useState(null)
    const [error, setError] = useState(null)
    const [loading, setLoading] = useState(true)
    const [notExisted, setNotExisted] = useState(null)
    const {getToken} = useAuth();
    const {user} = useUser();
    useEffect(() => {
        async function fetchQuizAndAttempts() {
            try {
                const token = await getToken();
                const response = await fetch(`${import.meta.env.VITE_API_URL}/attempts/${uuid}`, {
                    headers: {
                        Authorization: "Bearer " + token
                    }
                });
                if (!response.ok) {
                    if (response.status === 404) {
                        setNotExisted(true)
                        return;
                    } else {
                        throw new Error(`Couldn't get Attempt: ${response.status}`);
                    }
                }
                const attempt = await response.json();
                setAttemptDetails(attempt);

                const response_quiz = await fetch(`${import.meta.env.VITE_API_URL}/quizzes/${attempt.quiz_uuid}/info`, {
                    headers: {
                        Authorization: "Bearer " + token
                    }
                });
                if (!response_quiz.ok) {
                    if (response_quiz.status === 404) {
                        setNotExisted(true)
                        return;
                    } else {
                        throw new Error(`Couldn't get quiz: ${response_quiz.status}`);
                    }
                }
                setQuiz(await response_quiz.json());
            } catch (err) {
                setError(err.message);
            } finally {
                setLoading(false);
            }
        }

        fetchQuizAndAttempts();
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
    return (
        <div>
            <div className={"relative mx-auto w-fit"}>
                <h2 className={"text-white text-center text-xl md:text-2xl"}>{quiz.title}</h2>
                <div
                    className={"-mt-0.5 flex -rotate-3 items-baseline justify-end gap-1 whitespace-nowrap font-tektur md:absolute md:left-full md:top-full md:-mt-3 md:ml-1 md:origin-left md:-rotate-6 md:justify-start"}>
                    <h2 className={"text-sm text-white/60 md:text-base"}>by</h2>
                    <h2 className={"text-base font-bold md:text-xl"}>{quiz.author}</h2>
                </div>
            </div>

            <div className="mx-auto mt-8 flex w-full max-w-2xl flex-col gap-3 px-4">
                {attemptDetails.question.map((question, qIndex) => (
                    <div
                        key={question.uuid || question.id || qIndex}
                        className="flex w-full max-w-4xl flex-col items-center justify-center gap-4 rounded-2xl border border-[#03073D] bg-[#15194A] px-6 py-12 text-center text-white sm:px-12 sm:py-16">
                        <p className="text-sm text-white/90 sm:text-lg">{question.title}</p>
                        <div className={"grid grid-cols-2 w-full gap-4"}>
                            {question.answers.map((answer) => (
                                <div
                                    key={answer.uuid}
                                    className={`flex min-h-12 items-center justify-center rounded-xl px-4 py-3 font-semibold text-white transition w-full last:odd:col-span-2 ${
                                        answer.is_correct
                                            ? "bg-[#0E4A0D]/70 border border-[#0E4A0D]/60"
                                            : answer.is_chosen
                                                ? "bg-[#BB1400]/70 border border-[#BB1400]/60"
                                                : "bg-[#0F1444]"
                                    }`}>
                                    {answer.text}
                                </div>
                            ))}
                        </div>
                    </div>
                ))}
            </div>
        </div>
    );
}

export default DetailedAttemptPage;