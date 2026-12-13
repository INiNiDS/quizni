import {StrictMode} from 'react'
import {createRoot} from 'react-dom/client'
import './index.css'
import App from './App.jsx'
import {ClerkProvider} from "@clerk/react";
import {BrowserRouter} from "react-router";
import {dark} from "@clerk/ui/themes"

const PUBLISHABLE_KEY = import.meta.env.VITE_CLERK_PUBLISHABLE_KEY
if (!PUBLISHABLE_KEY) {
    throw new Error("Missing Publishable Key")
}


createRoot(document.getElementById('root')).render(
    <StrictMode>
        <ClerkProvider publishableKey={PUBLISHABLE_KEY} afterSignOutUrl={"/"} appearance={{
            theme: dark,
            variables: {
                colorPrimary: '#4F5BFF',
                colorBackground: '#15194A',
                colorInput: '#0B0F3D',
                colorForeground: '#FFFFFF',
                colorInputForeground: '#FFFFFF',
                borderRadius: '1rem'
            }
        }}>
            <BrowserRouter>
                <App/>
            </BrowserRouter>
        </ClerkProvider>
    </StrictMode>,
)
