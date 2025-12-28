import { Link, useLocation } from 'react-router-dom'

function Navbar() {
  const location = useLocation()
  const isActive = (path) => location.pathname === path

  return (
    <nav className="border-b border-blue-500/20 bg-black/50 backdrop-blur-md sticky top-0 z-50">
      <div className="container mx-auto px-6 py-4 flex justify-between items-center">
        <Link to="/" className="flex items-center gap-3 cursor-pointer">
          <span className="text-2xl font-bold text-blue-400">NearFlow</span>
        </Link>
        <div className="flex gap-6">
          <Link
            to="/"
            className={`font-medium transition cursor-pointer ${
              isActive('/') ? 'text-blue-400' : 'text-gray-400 hover:text-blue-400'
            }`}
          >
            About
          </Link>
          <Link
            to="/dashboard"
            className={`font-medium transition cursor-pointer ${
              isActive('/dashboard') ? 'text-blue-400' : 'text-gray-400 hover:text-blue-400'
            }`}
          >
            Dashboard
          </Link>
          <a
            href="https://github.com"
            target="_blank"
            rel="noopener noreferrer"
            className="text-gray-400 hover:text-blue-400 transition font-medium cursor-pointer"
          >
            GitHub
          </a>
        </div>
      </div>
    </nav>
  )
}

export default Navbar
