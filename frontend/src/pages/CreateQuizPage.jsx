import {useEffect, useState} from "react";
import {Link, useNavigate, useParams} from "react-router";
import {useAuth, useUser} from "@clerk/react";

function CreateQuizPage() {
    const [quizTitle, setQuizTitle] = useState("");
    const [questions, setQuestions] = useState([{
        title: "", answers: [{text: "", correct: true}, {text: "", correct: false},],
    },]);
    const [error, setError] = useState(null)
    const {uuid} = useParams();
    const [submitting, setSubmitting] = useState(false);
    const [submitError, setSubmitError] = useState(null);
    const {getToken} = useAuth();
    const {user} = useUser();
    const navigate = useNavigate();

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

    function handleNewQuestion() {
        setQuestions((prev) => [...prev, {
            title: "", answers: [{text: "", correct: true}, {text: "", correct: false}]
        }]);
    }

    function handleQuestionChange(newTitle, index) {
        setQuestions((prev) => prev.map((q, i) => (i === index ? {...q, title: newTitle} : q)));
    }

    return <div>
        <div className={"flex flex-col items-center justify-center gap-4 max-w-3xl mx-auto w-full px-4"}>
            <h2 className="text-3xl font-bold sm:text-4xl md:text-5xl text-white">Create Quiz</h2>
            <input className={"text-3xl text-center sm:text-4xl md:text-5xl outline-0"}
                   placeholder="Quiz Title" value={quizTitle} onChange={(e) => setQuizTitle(e.target.value)}/>
            {questions.map(({title, answers}, index) => (<div
                className={"flex w-full flex-col items-center justify-center gap-4 rounded-2xl  border-[#03073D] bg-[#15194A] px-6 py-12 text-center text-white sm:px-12 sm:py-16 border"}
                key={index}>
                    <textarea
                        className={"resize-none text-base sm:text-lg outline-0 w-full overflow-hidden text-center items-center"}
                        value={title} onInput={(e) => {
                        e.target.style.height = "auto";
                        e.target.style.height = `${e.target.scrollHeight}px`
                    }} rows={1} placeholder={"Some interesting question"} spellCheck={"false"} onChange={(text) => {
                        handleQuestionChange(text.target.value, index)
                    }}/>
            </div>))}
            <button type={"button"}
                    className={"flex h-60 w-full  cursor-pointer items-center justify-center rounded-2xl border-2 border-[#03073D] bg-[#15194A]/20 bg-[linear-gradient(146deg,rgba(255,255,255,0.09)_0%,rgba(255,255,255,0.01)_45%,rgba(255,255,255,0.05)_100%)] text-xl font-semibold text-white backdrop-blur-xl shadow-[inset_1px_1px_1px_rgba(255,255,255,0.20),inset_2px_3px_12px_rgba(255,255,255,0.10),inset_-1px_-2px_8px_rgba(255,255,255,0.05),0_8px_24px_rgba(0,0,0,0.3)] transition hover:bg-[#15194A]/35"}
                    onClick={handleNewQuestion}>+
                Question
            </button>
        </div>
    </div>;
}

export default CreateQuizPage;