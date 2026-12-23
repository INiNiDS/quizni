import {Link} from "react-router";

function NotFound() {
    return <div className="flex flex-1 items-center justify-center px-4">
            <div
                className="flex w-full max-w-2xl flex-col items-center justify-center gap-4 rounded-2xl border border-[#03073D] bg-[#15194A] px-6 py-12 text-center text-white sm:px-12 sm:py-16">
                <h1 className="text-3xl font-bold sm:text-4xl md:text-5xl">
                    Oops, there is a problem
                </h1>
                <p className="text-base text-white/90 sm:text-lg">We can't find this page</p>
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

export default NotFound;