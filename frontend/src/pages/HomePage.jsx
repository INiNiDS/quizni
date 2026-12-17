import {useEffect, useState} from "react";
import {useAuth} from "@clerk/react";

function HomePage() {
    const [quizzes, setQuizzes] = useState([]);
    const [loading, setLoading] = useState(true);
    const [error, setError] = useState(null);
    const {getToken} = useAuth();
    useEffect(() => {
        async function load() {
            try {
                const token = await getToken();
                console.log(import.meta.env.VITE_API_URL)
                const response = await fetch(`${import.meta.env.VITE_API_URL}/quizzes`, {
                    headers: {
                        Authorization: "Bearer " + token
                    }
                });
                if (!response.ok) {
                    throw new Error(`Couldn't get quizzes: ${response.status}`)
                }
                setQuizzes(await response.json());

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
        return <div className="flex min-h-[60vh] items-center justify-center px-4">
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
    return <div>

    </div>
}

export default HomePage