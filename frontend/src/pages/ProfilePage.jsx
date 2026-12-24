import {useAuth, UserProfile, useUser} from "@clerk/react";
import {Link} from "react-router";
import {useEffect, useState} from "react";

function ProfilePage({isSidebarOpen}) {
    const [myAttempts, setMyAttempts] = useState([]);
    const [loading, setLoading] = useState(true);
    const [error, setError] = useState(null);
    const {getToken} = useAuth();
    const {user} = useUser();
    useEffect(() => {
        async function load() {
            try {
                const token = await getToken();
                console.log(import.meta.env.VITE_API_URL)
                const response = await fetch(`${import.meta.env.VITE_API_URL}/my_attempts/`, {
                    headers: {
                        Authorization: "Bearer " + token
                    }
                });
                if (!response.ok) {
                    throw new Error(`Couldn't get attempts: ${response.status}`)
                }
                setMyAttempts(await response.json());
            } catch (err) {
                setError(err.message)
            } finally {
                setLoading(false)
            }
        }

        load();
    }, []);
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
    if (myAttempts.length === 0) {
        return <div className="flex min-h-[60vh] items-center justify-center px-4">
            <div
                className="flex w-full max-w-2xl flex-col items-center justify-center gap-4 rounded-2xl border border-[#03073D] bg-[#15194A] px-6 py-12 text-center text-white sm:px-12 sm:py-16">
                <h1 className="text-3xl font-bold sm:text-4xl md:text-5xl">
                    Oops, there is a problem
                </h1>
                <p className="text-base text-white/90 sm:text-lg">There are no quizzes, but you can create one</p>
                <Link to={"/create"}
                      className={"flex h-10 w-51.25 items-center justify-center bg-[#131B73]/20 font-semibold text-white backdrop-blur-md shadow-[0_4px_16px_rgba(0,0,0,0.25),inset_0_1px_0_rgba(255,255,255,0.15)] transition hover:bg-[#131B73]/30 rounded-xl"}>Create
                    Quiz</Link>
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
    return <div className={"flex justify-center items-center flex-col gap-10"}>
        <UserProfile routing={"hash"}/>
        <div
            className={`mx-auto flex w-full ${isSidebarOpen ? "max-w-7xl" : ""} flex-wrap justify-center gap-4`}>

            {myAttempts.map((myAttempt) => {
                return <div key={myAttempt.uuid}
                            className={`flex w-full ${
                                isSidebarOpen 
                                    ? "lg:w-[calc(33.333%-0.67rem)]" // 67?
                                    : "lg:w-[calc(25%-0.75rem)]"
                            } flex-col items-center  gap-4 rounded-2xl border border-[#03073D] bg-[#15194A] p-6 text-center text-white`}>
                    <h2 className={"text-xl font-bold  md:text-2xl"}>{myAttempt.quiz_title}</h2>
                    <div className={"h-px w-full bg-white/10"}></div>
                    <div className="flex items-center justify-between w-full">
                        <h2 className={"text-base font-bold  md:text-xl"}>{myAttempt.correct_answers}/{myAttempt.question_count}</h2>
                        <div className={"ml-auto font-tektur gap-1 flex items-baseline"}>
                            <h2 className={"text-sm text-white/60  md:text-base"}>by</h2>
                            <h2 className={"text-base font-bold md:text-xl "}> {myAttempt.quiz_author}</h2>
                        </div>
                    </div>
                    <div className={"mt-auto pt-6 flex flex-col gap-3 w-full items-center"}>
                        <Link to={`/attempt/${myAttempt.uuid}`}
                              className={"flex h-10 w-full items-center justify-center bg-[#131B73]/20 font-semibold text-white backdrop-blur-md shadow-[0_4px_16px_rgba(0,0,0,0.25),inset_0_1px_0_rgba(255,255,255,0.15)] transition hover:bg-[#131B73]/30 rounded-xl"}>Check</Link>
                        <Link to={`/quiz/${myAttempt.quiz_uuid}/leaderboard`}
                              className={"flex h-10 w-full items-center justify-center bg-[#0F1444] font-semibold text-white transition hover:bg-[#131B73] rounded-xl"}>Leaderboard</Link>
                    </div>
                </div>
            })}
        </div>
    </div>
}

export default ProfilePage;