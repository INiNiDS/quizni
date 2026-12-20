import {NavLink} from "react-router";
import {UserButton} from "@clerk/react";

export function Sidebar({on_close, is_open}) {
    return <aside
        className={`fixed inset-y-0 left-0 z-50 md:static h-full bg-[#050A39] flex flex-col shrink-0 transition-all duration-300 ease-in-out overflow-hidden ${is_open ? "w-64 border-r border-[#1623C1] opacity-100" : "w-0 border-r-0 opacity-0"}`}>
        <div className={"w-64 h-full flex flex-col p-6"}>
            <button
                className={"self-end size-14 rounded-full flex items-center justify-center bg-[#090F53] border border-[#000000] text-white text-xs hover:brightness-125 transition cursor-pointer"}
                onClick={on_close}>
                <svg fillRule="evenodd" clipRule="evenodd" strokeLinejoin="round" strokeMiterlimit="1.414"
                     xmlns="http://www.w3.org/2000/svg" aria-label="view-back" viewBox="0 0 32 32"
                     preserveAspectRatio="xMidYMid meet" fill="currentColor" className={"size-7"}>
                    <path
                        d="M19.768,23.89c0.354,-0.424 0.296,-1.055 -0.128,-1.408c-1.645,-1.377 -5.465,-4.762 -6.774,-6.482c1.331,-1.749 5.1,-5.085 6.774,-6.482c0.424,-0.353 0.482,-0.984 0.128,-1.408c-0.353,-0.425 -0.984,-0.482 -1.409,-0.128c-1.839,1.532 -5.799,4.993 -7.2,6.964c-0.219,0.312 -0.409,0.664 -0.409,1.054c0,0.39 0.19,0.742 0.409,1.053c1.373,1.932 5.399,5.462 7.2,6.964l0.001,0.001c0.424,0.354 1.055,0.296 1.408,-0.128Z"/>
                </svg>
                {/* icons.hackclub.com */}
            </button>
            <nav className={"flex flex-col gap-4 mt-6"}>
                <NavLink to={"/"} end={true}
                         className={({isActive}) => `${isActive ? "text-3xl font-bold text-white underline underline-offset-8" : "text-2xl text-slate-300 hover:text-white transition"}}`}>Home</NavLink>
                <NavLink to={"/my-quizzes"}
                         className={({isActive}) => `${isActive ? "text-3xl font-bold text-white underline underline-offset-8" : "text-2xl text-slate-300 hover:text-white transition"}}`}> My
                    Quizzes</NavLink> {/* Created by you. I'm just a chill guy who can improve your...*/}
                <NavLink to={"/profile"}
                         className={({isActive}) => `${isActive ? "text-3xl font-bold text-white underline underline-offset-8" : "text-2xl text-slate-300 hover:text-white transition"}}`}>Profile</NavLink>
            </nav>
            <div className={"mt-auto flex flex-col gap-4"}>
                <NavLink to={"/create"} className={({isActive}) => `${isActive ? "w-0 opacity-0" : "w-full opacity-100 text-2xl text-slate-300 hover:text-white transition"}`}>+ Create Quiz</NavLink>
                <UserButton showName={true}></UserButton>
            </div>
        </div>
    </aside>

}