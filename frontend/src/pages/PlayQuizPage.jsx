import {useEffect, useState} from "react";
import {Link, useParams} from "react-router";
import {useAuth} from "@clerk/react";

function PlayQuizPage() {
    const [quiz, setQuiz] = useState(null)
    const [error, setError] = useState(null)
    const [loading, setLoading] = useState(true)
    const [alreadyCompleted, setAlreadyCompleted] = useState(false)
    const [notExisted, setNotExisted] = useState(false)
    const {uuid} = useParams();
    const [selectedAnswers, setSelectedAnswers] = useState({});

    const {getToken} = useAuth();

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
                      className={"flex h-10 w-full items-center justify-center bg-[#0F1444] font-semibold text-white transition hover:bg-[#131B73] rounded-xl"}>Go to home</Link>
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
                      className={"flex h-10 w-full items-center justify-center bg-[#0F1444] font-semibold text-white transition hover:bg-[#131B73] rounded-xl"}>Go to home</Link>
            </div>
        </div>
    }
    return <div>
        <h2 className={"text-white text-center text-xl md:text-2xl"}>Haven Quiz</h2>

    </div>
}

export default PlayQuizPage;