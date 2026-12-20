import {Link, useParams} from "react-router";
import {useEffect, useState} from "react";
import {useAuth, useUser} from "@clerk/react";
import {toWordsOrdinal} from "number-to-words";

function LeaderboardPage() {
    const {uuid} = useParams();
    const [attempts, setAttempts] = useState(null)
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
                const response = await fetch(`${import.meta.env.VITE_API_URL}/quizzes/${uuid}/leaderboard`, {
                    headers: {
                        Authorization: "Bearer " + token
                    }
                });
                if (!response.ok) {
                    if (response.status === 404) {
                        setNotExisted(true)
                        return;
                    } else {
                        throw new Error(`Couldn't get leaderboard: ${response.status}`);
                    }
                }
                setAttempts(await response.json());

                const response_quiz = await fetch(`${import.meta.env.VITE_API_URL}/quizzes/${uuid}/info`, {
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
    const myIndex = attempts.findIndex(a => a.nickname === user.username);
    const isCompleted = myIndex !== -1;
    const myRank = myIndex + 1;
    const playBtn = "flex h-10 items-center justify-center bg-[#131B73]/20 font-semibold text-white backdrop-blur-md shadow-[0_4px_16px_rgba(0,0,0,0.25),inset_0_1px_0_rgba(255,255,255,0.15)] transition hover:bg-[#131B73]/30 rounded-xl"
    return <div>
        <div className={"relative mx-auto w-fit"}>
            <h2 className={"text-white text-center text-xl md:text-2xl"}>{quiz.title}</h2>
            <div
                className={"-mt-0.5 flex -rotate-3 items-baseline justify-end gap-1 whitespace-nowrap font-tektur md:absolute md:left-full md:top-full md:-mt-3 md:ml-1 md:origin-left md:-rotate-6 md:justify-start"}>
                <h2 className={"text-sm text-white/60  md:text-base"}>by</h2>
                <h2 className={"text-base font-bold md:text-xl "}> {quiz.author}</h2>
            </div>
        </div>
        {attempts.length > 0 && (!isCompleted ? <div className={"mx-auto mt-8 w-40 md:w-52"}>
                <Link to={`/quiz/${uuid}/`}
                      className={`${playBtn} w-full`}>Play</Link>
            </div> : <div
                className={"mx-auto mt-8 w-40 md:w-52 flex max-w-2xl items-center justify-center gap-1 rounded-2xl border-2 border-[#03073D] bg-[#15194A] text-center text-white p-1"}>
                <div className={"bg-[#1107a6] px-1 py-0.5 rounded-xl font-tektur"}>
                    YOU
                </div>
                is
                <div className={"font-bold"}> {toWordsOrdinal(myRank)} </div>
            </div>
        )}
        {attempts.length === 0 ? <div>
            <div className="mt-8 flex flex-1 items-center justify-center px-4">
                <div
                    className="flex w-full max-w-2xl flex-col items-center justify-center gap-4 rounded-2xl border border-[#03073D] bg-[#15194A] px-6 py-12 text-center text-white sm:px-12 sm:py-16">
                    <h1 className="text-3xl font-bold sm:text-4xl md:text-5xl">
                        Nobody completed that quiz yet, be first!
                    </h1>
                    <Link to={`/quiz/${uuid}/`}
                          className={`${playBtn} w-full mt-4`}>Play</Link>
                    <Link to={`/`}
                          className={"flex h-10 w-full items-center justify-center bg-[#0F1444] font-semibold text-white transition hover:bg-[#131B73] rounded-xl"}>Go
                        to home</Link>
                </div>
            </div>
        </div> : <div className="mx-auto mt-8 flex w-full max-w-2xl flex-col gap-3 px-4">
            {attempts.map((attempt, i) => {
                const isMe = attempt.nickname === user.uersername
                return <Link
                    to={`/attempt/${attempt.uuid}/`}
                    key={attempt.uuid}
                    className={`flex h-12 w-full items-center justify-between rounded-xl bg-[#0F1444]/20 px-4 font-tektur font-semibold text-white backdrop-blur-md shadow-[0_4px_16px_rgba(0,0,0,0.25),inset_0_1px_0_rgba(255,255,255,0.15)] transition hover:bg-[#131B73]/30 cursor-pointer ${isMe ? "border-4 border-[#120b8c]" : ""}`}
                >
                    <div className="flex items-baseline gap-3">
                        <span className="text-sm text-white/50 md:text-base">{i + 1}</span>
                        <span className="text-base font-bold md:text-xl">{attempt.nickname}</span>
                        {isMe && <div className={"bg-[#1107a6] px-1 py-0.5 rounded-xl"}>
                            YOU
                        </div>}
                    </div>


                    <span
                        className="text-base font-bold md:text-xl">{attempt.correct_answers}/{quiz.question_count}</span>
                </Link>
            })}
        </div>}
    </div>
}

export default LeaderboardPage;