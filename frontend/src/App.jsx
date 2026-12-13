import {useState} from "react";
import {useLocation} from "react-router";
import {Show, SignInButton} from "@clerk/react";

function App() {
    let isSidebarOpen = useState(window.innerWidth >= 768);
    let location = useLocation();
    return (
        <>
            <div className={"min-h-screen bg-[#0B0F3D] text-white"}>
                <Show when="signed-out">
                    <div className={"min-h-screen flex items-center justify-center p-6"}>
                        <div
                            className={"bg-[#15194A] border border-[#03073D] rounded-2xl p-5 sm:p-8 max-w-[566px] w-full text-center"}>
                            <h1 className={"text-[32px] sm:text-[40px] md:text-5x1 lg:text-[64px] font-bold"}>Quizni</h1>
                            <p className={"mt-2 mb-6 text-sm sm:text-base md:text-lg"}>Quizni your friends</p>
                            <SignInButton mode={"modal"}>
                                <button
                                    className={"w-full max-w-[502px] h-12 sm:h-14 md:h-16 lg:h-[76px] bg-[#0F1444] border border-black rounded-none text-white text-base sm:text-lg md:text-xl lg:text-2xl font-bold hover:brightness-125 transition"}>Sign
                                    In
                                </button>
                            </SignInButton>
                        </div>
                    </div>
                </Show>
            </div>
        </>
    );
}

export default App
