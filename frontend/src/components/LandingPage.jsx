import { useEffect } from 'react'
import { Link } from 'react-router-dom'
import AOS from 'aos'
import 'aos/dist/aos.css'
import { API_ENDPOINTS } from '../config'

function LandingPage() {
  useEffect(() => {
    AOS.init({
      duration: 800,
      easing: 'ease-in-out',
      once: true
    })
  }, [])

  return (
    <div className="min-h-screen">
      <div className="container mx-auto px-6 py-16">
        {/* Hero Section */}
        <div className="text-center mb-16" data-aos="fade-up">
          <h1 className="text-6xl md:text-7xl font-extrabold mb-4 text-blue-400">
            NearFlow
          </h1>
          <p className="text-xl text-gray-400 mb-8 max-w-3xl mx-auto">
            Real-time Server-Sent Events stream for NEAR blockchain blocks. 
            Monitor live blocks with comprehensive metrics and analytics.
          </p>
          <Link
            to="/dashboard"
            className="inline-block px-8 py-3 bg-blue-600 hover:bg-blue-700 rounded-lg font-medium transition text-white cursor-pointer"
          >
            Open Dashboard
          </Link>
        </div>

        {/* Features */}
        <div className="mb-16">
          <h2 className="text-3xl font-bold mb-8 text-blue-400 text-center" data-aos="fade-up">Features</h2>
          <div className="grid md:grid-cols-2 lg:grid-cols-3 gap-6">
            <FeatureCard
              icon="⚡"
              title="Real-time streaming"
              description="Server-Sent Events endpoint for live NEAR block data as blocks are finalized."
              delay="0"
            />
            <FeatureCard
              icon="🔄"
              title="Automatic catch-up"
              description="Resume from any block height with built-in ring buffer for fast catch-up."
              delay="100"
            />
            <FeatureCard
              icon="🔒"
              title="Finality guarantee"
              description="Only streams finalized blocks, ensuring data consistency and reliability."
              delay="200"
            />
            <FeatureCard
              icon="📦"
              title="Batch processing"
              description="Efficiently handles multiple new blocks per poll with smart batching."
              delay="300"
            />
            <FeatureCard
              icon="🚀"
              title="Self-hostable"
              description="Open source and easy to deploy with Docker or build from source."
              delay="400"
            />
            <FeatureCard
              icon="📊"
              title="Analytics"
              description="Real-time charts and metrics for block rate, chunks, and more."
              delay="500"
            />
          </div>
        </div>

        {/* Quick Start */}
        <div className="mb-16">
          <h2 className="text-3xl font-bold mb-8 text-blue-400 text-center" data-aos="fade-up">Quick Start</h2>
          <div className="space-y-4 max-w-4xl mx-auto">
            <CodeBlock
              title="cURL"
              code={`curl -N ${API_ENDPOINTS.stream}`}
              delay="0"
            />
            <CodeBlock
              title="JavaScript / TypeScript"
              code={`const eventSource = new EventSource("${API_ENDPOINTS.stream}")

eventSource.addEventListener("block", (event) => {
  const block = JSON.parse(event.data)
  console.log("Block", event.lastEventId, block)
})`}
              delay="100"
            />
          </div>
        </div>

        {/* API Documentation */}
        <div className="mb-16">
          <h2 className="text-3xl font-bold mb-8 text-blue-400 text-center" data-aos="fade-up">API Documentation</h2>
          <div className="bg-gray-900/50 border border-blue-500/20 rounded-lg p-6 max-w-4xl mx-auto" data-aos="fade-up">
            <h3 className="text-xl font-semibold mb-3 text-blue-300">
              <code className="text-blue-400">GET /api/stream</code>
            </h3>
            <p className="text-gray-400 mb-4">
              Server-Sent Events endpoint for real-time block streaming.
            </p>
            <h4 className="font-semibold mb-2 text-blue-300">Query Parameters</h4>
            <div className="bg-black/30 rounded p-4 mb-4">
              <code className="text-sm text-gray-300">
                <span className="text-blue-400">from_height</span>
                <span className="text-gray-500"> (optional)</span> -{' '}
                <span className="text-gray-300">Resume stream from block height</span>
              </code>
            </div>
          </div>
        </div>
      </div>
    </div>
  )
}

function FeatureCard({ icon, title, description, delay }) {
  return (
    <div
      className="bg-gray-900/50 border border-blue-500/20 rounded-lg p-6 hover:border-blue-500/40 transition cursor-pointer"
      data-aos="fade-up"
      data-aos-delay={delay}
    >
      <div className="w-12 h-12 bg-blue-600/20 rounded-lg flex items-center justify-center mb-4 text-2xl">
        {icon}
      </div>
      <h3 className="text-lg font-semibold mb-2 text-blue-300">{title}</h3>
      <p className="text-gray-400">{description}</p>
    </div>
  )
}

function CodeBlock({ title, code, delay }) {
  return (
    <div
      className="bg-gray-900/50 border border-blue-500/20 rounded-lg overflow-hidden"
      data-aos="fade-up"
      data-aos-delay={delay}
    >
      <div className="px-4 py-2 bg-gray-800/50 border-b border-blue-500/20 text-sm text-blue-300/70 font-medium">
        {title}
      </div>
      <pre className="p-4 overflow-x-auto">
        <code className="mono text-gray-300 text-sm">{code}</code>
      </pre>
    </div>
  )
}

export default LandingPage
