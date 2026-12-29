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

    function handleAnswerChange(newAnswer, qIndex, aIndex) {
        setQuestions((prev) => prev.map((q, i) => (i === qIndex ? {
            ...q, answers: q.answers.map((ans, j) => j === aIndex ? {...ans, text: newAnswer} : ans)
        } : q)));
    }

    function handleAnswerCorrectChange(qIndex, aIndex) {
        setQuestions((prev) => prev.map((q, i) => i === qIndex ? {
            ...q,
            answers: q.answers.map((ans, j) => ({...ans, correct: j === aIndex}))
        } : q));
    }

    function handleNewAnswer(qIndex) {
        setQuestions((prev) => prev.map((q, i) => (i === qIndex ? {
            ...q, answers: [...q.answers, {text: "", correct: false}]
        } : q)));
    }

    function handleDeleteQuestion(qIndex) {
        setQuestions((prev) => prev.filter((_, i) => i !== qIndex));
    }

    function handleDeleteAnswer(qIndex, aIndex) {
        setQuestions((prev) => prev.map((q, i) => i === qIndex ? {
            ...q,
            answers: q.answers.filter((_, j) => j !== aIndex)
        } : q));
    }

    return <div>
        <div className={"flex flex-col items-center justify-center gap-4 max-w-3xl mx-auto w-full px-4"}>
            <h2 className="text-3xl font-bold sm:text-4xl md:text-5xl text-white">Create Quiz</h2>
            <input className={"text-3xl text-center sm:text-4xl md:text-5xl outline-0"}
                   placeholder="Quiz Title" value={quizTitle} onChange={(e) => setQuizTitle(e.target.value)}/>
            {questions.map(({title, answers}, index) => (<div
                className={"flex w-full flex-col items-center justify-center gap-10 rounded-2xl  border-[#03073D] bg-[#15194A] px-6 py-12 text-center text-white sm:px-12 sm:py-16 border relative"}
                key={index}>
                <DeleteButton size={2} onClick={() => handleDeleteQuestion(index)}/>
                <textarea
                    className={"resize-none text-base sm:text-lg outline-0 w-full overflow-hidden text-center items-center"}
                    value={title} onInput={(e) => {
                    e.target.style.height = "auto";
                    e.target.style.height = `${e.target.scrollHeight}px`
                }} rows={1} placeholder={"Some interesting question"} spellCheck={"false"} onChange={(text) => {
                    handleQuestionChange(text.target.value, index)
                }}/>

                <div className={"grid grid-cols-2 w-full gap-4"}>
                    {answers.map(({title, correct}, aIndex) => (<div key={aIndex}
                                                                     onClick={() => {
                                                                         handleAnswerCorrectChange(index, aIndex);
                                                                     }}
                                                                     className={`${correct
                                                                         ? "bg-[#0E4A0D]/20 backdrop-blur-md shadow-[0_4px_16px_rgba(0,0,0,0.25),inset_0_1px_0_rgba(255,255,255,0.15)]"
                                                                         : "bg-[#0F1444] hover:bg-[#131B73] cursor-pointer"
                                                                     } flex min-h-12 w-full  items-center justify-center rounded-xl px-4 py-3 font-semibold text-white transition last:odd:col-span-2 relative`}>
                            <DeleteButton size={1} onClick={() => {handleDeleteAnswer(index, aIndex)}}/>
                            <textarea rows={1} placeholder="Interesting Answer" value={title}
                                      onClick={(e) => e.stopPropagation()}
                                      onInput={(e) => {
                                          e.target.style.height = "auto";
                                          e.target.style.height = `${e.target.scrollHeight}px`
                                      }}
                                      onChange={(e) => handleAnswerChange(e.target.value, index, aIndex)}
                                      className="w-full resize-none overflow-hidden text-center text-base sm:text-lg md:text-xl outline-0"/>
                        </div>
                    ))}
                    <button type={"button"}
                            className={"flex min-h-12 w-full  cursor-pointer items-center justify-center rounded-2xl border-2 border-[#03073D] bg-[#15194A]/20 bg-[linear-gradient(146deg,rgba(255,255,255,0.09)_0%,rgba(255,255,255,0.01)_45%,rgba(255,255,255,0.05)_100%)] text-xl font-semibold text-white backdrop-blur-xl shadow-[inset_1px_1px_1px_rgba(255,255,255,0.20),inset_2px_3px_12px_rgba(255,255,255,0.10),inset_-1px_-2px_8px_rgba(255,255,255,0.05),0_8px_24px_rgba(0,0,0,0.3)] transition hover:bg-[#15194A]/35 last:odd:col-span-2"}
                            onClick={() => handleNewAnswer(index)}>+
                        Answer
                    </button>
                </div>
            </div>))}
            <button type={"button"}
                    className={"flex h-60 w-full  cursor-pointer items-center justify-center rounded-2xl border-2 border-[#03073D] bg-[#15194A]/20 bg-[linear-gradient(146deg,rgba(255,255,255,0.09)_0%,rgba(255,255,255,0.01)_45%,rgba(255,255,255,0.05)_100%)] text-xl font-semibold text-white backdrop-blur-xl shadow-[inset_1px_1px_1px_rgba(255,255,255,0.20),inset_2px_3px_12px_rgba(255,255,255,0.10),inset_-1px_-2px_8px_rgba(255,255,255,0.05),0_8px_24px_rgba(0,0,0,0.3)] transition hover:bg-[#15194A]/35"}
                    onClick={handleNewQuestion}>+
                Question
            </button>
        </div>
    </div>;
}

function DeleteButton({size, onClick}) { // size is representing multiplayer
    return <button
        style={{width: 21 * size, height: 21 * size, top: -6 * size, right: -6 * size}} // Why Tailwind doesn't support like this...
        className={"absolute grid  cursor-pointer place-items-center rounded-full bg-[#D9D9D9]/20 backdrop-blur-xs shadow-[inset_1px_1px_1px_rgba(255,255,255,0.5),inset_-1px_-1px_1px_rgba(255,255,255,0.3),0_4px_12px_rgba(0,0,0,0.3)]"}
        type={"button"} aria-label={"Delete"} onClick={onClick}>
        <svg viewBox="0 0 12 12" fill="none" className="size-3 stroke-red-600" strokeWidth="1.5" strokeLinecap="round">
            <path d="M2 2l8 8M10 2L2 10"/>
        </svg>
    </button>
}

export default CreateQuizPage;