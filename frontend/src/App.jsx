import {useState} from "react";
import {Show, SignInButton, UserButton} from "@clerk/react";
import {Sidebar} from "./components/Sidebar.jsx"
import {Route, Routes} from "react-router";
import HomePage from "./pages/HomePage.jsx";
import PlayQuizPage from "./pages/PlayQuizPage.jsx";
import LeaderboardPage from "./pages/LeaderboardPage.jsx";
import DetailedAttemptPage from "./pages/DetailedAttemptPage.jsx";
import NotFound from "./pages/NotFound.jsx";
import ProfilePage from "./pages/ProfilePage.jsx";
import CreateQuizPage from "./pages/CreateQuizPage.jsx";

function App() {
    const [isSidebarOpen, setIsSidebarOpen] = useState(window.innerWidth >= 768);
    return (<>
        <div className={"min-h-screen bg-[#0B0F3D] text-white"}>
            <Show when="signed-out">
                <div className={"min-h-screen flex items-center justify-center p-6"}>
                    <div
                        className={"bg-[#15194A] border border-[#03073D] rounded-2xl p-5 sm:p-8 max-w-141.5 w-full text-center"}>
                        <h1 className={"text-[32px] sm:text-[40px] md:text-5xl lg:text-[64px] font-bold"}>Quizni</h1>
                        <p className={"mt-2 mb-6 text-sm sm:text-base md:text-lg"}>Quizni your friends</p>
                        <SignInButton mode={"modal"}>
                            <button
                                className={"w-full max-w-125.5 h-12 sm:h-14 md:h-16 lg:h-19 bg-[#0F1444] border border-black rounded-none text-white text-base sm:text-lg md:text-xl lg:text-2xl font-bold hover:brightness-125 transition"}>Sign
                                In
                            </button>
                        </SignInButton>
                    </div>
                </div>
            </Show>
            <Show when="signed-in">
                <div className={"flex h-screen overflow-hidden"}>
                    <Sidebar on_close={() => setIsSidebarOpen(false)} is_open={isSidebarOpen}/>
                    <main className={"flex-1  p-6 md:p-10 relative h-full overflow-y-auto"}>
                        <h1 className={"text-[32px] sm:text-[40px] md:text-5xl lg:text-[64px] font-bold text-center mb-8"}>Quizni</h1>
                        <Routes>
                            <Route path={"/"} element={<HomePage isSidebarOpen={isSidebarOpen} onlyMine={false} />}/>
                            <Route path={"/create"} element={<CreateQuizPage />}/>
                            <Route path={"/my-quizzes"} element={<HomePage isSidebarOpen={isSidebarOpen} onlyMine={true} />}/>
                            <Route path={"/quiz/:uuid"} element={<PlayQuizPage />}/>
                            <Route path={"/quiz/:uuid/leaderboard"} element={<LeaderboardPage/>}/>
                            <Route path={"/attempt/:uuid/"} element={<DetailedAttemptPage/>}/>
                            <Route path={"/profile"} element={<ProfilePage isSidebarOpen={isSidebarOpen}/>}/>
                            <Route path={"*"} element={<NotFound />}/>
                        </Routes>
                        {
                            !isSidebarOpen && <button
                                className={"absolute size-14 rounded-full flex items-center justify-center bg-[#090F53] border border-[#000000] text-white text-xs hover:brightness-125 transition cursor-pointer top-6 left-6 md:left-10 md:top-10"}
                                onClick={() => setIsSidebarOpen(true)}>
                                <svg fillRule="evenodd" clipRule="evenodd" strokeLinejoin="round"
                                     strokeMiterlimit="1.414" xmlns="http://www.w3.org/2000/svg"
                                     aria-label="view-forward" viewBox="0 0 32 32" preserveAspectRatio="xMidYMid meet"
                                     fill="currentColor" className={"size-7"}>
                                    <path
                                        d="M12.982,23.89c-0.354,-0.424 -0.296,-1.055 0.128,-1.408c1.645,-1.377 5.465,-4.762 6.774,-6.482c-1.331,-1.749 -5.1,-5.085 -6.774,-6.482c-0.424,-0.353 -0.482,-0.984 -0.128,-1.408c0.353,-0.425 0.984,-0.482 1.409,-0.128c1.839,1.532 5.799,4.993 7.2,6.964c0.219,0.312 0.409,0.664 0.409,1.054c0,0.39 -0.19,0.742 -0.409,1.053c-1.373,1.932 -5.399,5.462 -7.2,6.964l-0.001,0.001c-0.424,0.354 -1.055,0.296 -1.408,-0.128Z"/>
                                </svg>
                                {/* icons.hackclub.com */}
                            </button>
                        }
                        {
                            !isSidebarOpen && <div className={"absolute top-6 right-6 md:top-10 md:right-10"}>
                                <UserButton showName={false}></UserButton>
                            </div>
                        }
                    </main>
                </div>
            </Show>
        </div>
    </>);
}

export default App
