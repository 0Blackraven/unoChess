import React from 'react'

const LeftSidebar = () => {
  return (
    <div className='h-full w-full flex-col space-y-4'>
        {/* logo */}
        <div>UnoChess</div>
        <div className='flex-col'>
            <div>
                <span>My Stats</span>
            </div>
            <div>
                <span>Game History</span>
            </div>     
        </div>
        <div>
            <span>Friends</span>
            <div className='w-full mx-2 rounded-xs h-120 border'>
                Here Friends ayega
            </div>
        </div>
        <div className=''>
            <div className='border flex'>
                <div>
                    <img src='something' alt='pf'/>
                </div>
                <span>Account</span>
            </div>
            <div className='flex gap-2'>
                <button className='border rounded-sm p-2 flex-1'>Notif</button>
                <button className='border rounded-sm p-2 flex-1'>Setting</button>
            </div>
        </div>
    </div>
  )
}

export default LeftSidebar