import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import './index.css'
import App from './App.tsx'
import { MoveCacheProvider } from './hooooooooooks/MoveCacheContext'
import { SocketProvider } from './hooooooooooks/SocketContext'

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <MoveCacheProvider>
      <SocketProvider>
        <App />
      </SocketProvider>
    </MoveCacheProvider>
  </StrictMode>,
)
