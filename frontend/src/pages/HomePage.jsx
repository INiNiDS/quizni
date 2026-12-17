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

            }
            catch (err) {
                setError(err.message)
            }
            finally {
                setLoading(false)
            }
        }
        load();
    }, []);
    return <div>

    </div>
}

export default HomePage