import { useEffect, useRef, useState } from 'react'
import { Line } from 'react-chartjs-2'
import {
  Chart as ChartJS,
  CategoryScale,
  LinearScale,
  PointElement,
  LineElement,
  Title,
  Tooltip,
  Legend,
  Filler
} from 'chart.js'
import { API_ENDPOINTS } from '../config'

ChartJS.register(
  CategoryScale,
  LinearScale,
  PointElement,
  LineElement,
  Title,
  Tooltip,
  Legend,
  Filler
)

function Dashboard() {
  const [blocksReceived, setBlocksReceived] = useState(0)
  const [avgChunks, setAvgChunks] = useState(0)
  const [blocksPerMin, setBlocksPerMin] = useState(0)
  const [latestHeight, setLatestHeight] = useState('-')
  const [currentRate, setCurrentRate] = useState('0/min')
  const [totalChunks, setTotalChunks] = useState(0)
  const [detailHeight, setDetailHeight] = useState('-')
  const [detailTimestamp, setDetailTimestamp] = useState('-')
  const [detailChunks, setDetailChunks] = useState('-')
  const [detailHash, setDetailHash] = useState('-')
  const [blocks, setBlocks] = useState([])
  const [showApiInfo, setShowApiInfo] = useState(false)
  
  const chartDataRef = useRef({
    labels: [],
    blockRate: [],
    chunkCount: []
  })
  const startTimeRef = useRef(Date.now())
  const totalChunksRef = useRef(0)
  const eventSourceRef = useRef(null)
  const maxChartPoints = 30

  const chartData = {
    labels: chartDataRef.current.labels,
    datasets: [
      {
        label: 'Blocks/min',
        data: chartDataRef.current.blockRate,
        borderColor: 'rgb(59, 130, 246)',
        backgroundColor: 'rgba(59, 130, 246, 0.1)',
        tension: 0.4,
        fill: true
      },
      {
        label: 'Chunks',
        data: chartDataRef.current.chunkCount,
        borderColor: 'rgb(96, 165, 250)',
        backgroundColor: 'rgba(96, 165, 250, 0.1)',
        tension: 0.4,
        fill: true,
        yAxisID: 'y1'
      }
    ]
  }

  const chartOptions = {
    responsive: true,
    maintainAspectRatio: false,
    plugins: {
      legend: {
        labels: {
          color: 'rgba(255, 255, 255, 0.8)'
        }
      }
    },
    scales: {
      x: {
        ticks: { color: 'rgba(255, 255, 255, 0.6)' },
        grid: { color: 'rgba(59, 130, 246, 0.1)' }
      },
      y: {
        ticks: { color: 'rgba(255, 255, 255, 0.6)' },
        grid: { color: 'rgba(59, 130, 246, 0.1)' }
      },
      y1: {
        type: 'linear',
        display: true,
        position: 'right',
        ticks: { color: 'rgba(255, 255, 255, 0.6)' },
        grid: { drawOnChartArea: false }
      }
    }
  }

  useEffect(() => {
    const eventSource = new EventSource(API_ENDPOINTS.stream)
    eventSourceRef.current = eventSource

    eventSource.addEventListener('block', (event) => {
      try {
        const block = JSON.parse(event.data)
        
        const header = block.header || block.block?.header || {}
        const blockHeight = header.height || parseInt(event.lastEventId) || 0
        const blockHash = header.hash || 'unknown'
        const timestamp = header.timestamp 
          ? new Date(parseInt(header.timestamp) / 1000000) 
          : new Date()
        const chunks = block.chunks || block.block?.chunks || []
        const chunkCount = Array.isArray(chunks) ? chunks.length : 0
        const transactions = block.transactions || block.block?.transactions || []
        const transactionCount = Array.isArray(transactions) ? transactions.length : 0
        const gasUsed = block.gas_used || block.block?.gas_used || 0
        
        setBlocksReceived(prev => {
          const newCount = prev + 1
          totalChunksRef.current += chunkCount
          setAvgChunks((totalChunksRef.current / newCount).toFixed(1))
          
          const elapsed = (Date.now() - startTimeRef.current) / 1000 / 60
          const blocksPerMinValue = elapsed > 0 
            ? (newCount / elapsed).toFixed(1) 
            : 0
          setBlocksPerMin(blocksPerMinValue)
          
          const now = new Date().toLocaleTimeString()
          chartDataRef.current.labels.push(now)
          chartDataRef.current.blockRate.push(parseFloat(blocksPerMinValue))
          chartDataRef.current.chunkCount.push(chunkCount)
          
          if (chartDataRef.current.labels.length > maxChartPoints) {
            chartDataRef.current.labels.shift()
            chartDataRef.current.blockRate.shift()
            chartDataRef.current.chunkCount.shift()
          }
          
          setCurrentRate(blocksPerMinValue + '/min')
          
          return newCount
        })
        setLatestHeight(blockHeight.toLocaleString())
        setTotalChunks(totalChunksRef.current.toLocaleString())
        
        setDetailHeight(blockHeight.toLocaleString())
        setDetailTimestamp(timestamp.toLocaleTimeString())
        setDetailChunks(chunkCount)
        const truncatedHash = blockHash.length > 20 
          ? blockHash.substring(0, 10) + '...' + blockHash.substring(blockHash.length - 10)
          : blockHash
        setDetailHash(truncatedHash)
        
        const displayHash = blockHash.length > 16
          ? blockHash.substring(0, 8) + '...' + blockHash.substring(blockHash.length - 8)
          : blockHash
        
        addBlock(blockHeight, displayHash, blockHash, timestamp, chunkCount, transactionCount, gasUsed)
      } catch (e) {
        console.error('Error parsing block:', e)
      }
    })

    eventSource.addEventListener('ping', () => {})

    eventSource.onerror = () => {
      console.error('SSE connection error')
    }

    return () => {
      eventSource.close()
    }
  }, [])

  const addBlock = (height, truncatedHash, fullHash, timestamp, chunkCount, transactionCount, gasUsed) => {
    const blockData = {
      height,
      truncatedHash,
      fullHash,
      timestamp,
      chunkCount,
      transactionCount,
      gasUsed
    }
    
    setBlocks(prev => {
      const newBlocks = [blockData, ...prev]
      return newBlocks.slice(0, 15)
    })
  }

  return (
    <div className="min-h-screen">
      <div className="container mx-auto px-6 py-8">
        {/* Header */}
        <div className="mb-8">
          <h1 className="text-4xl font-bold mb-2 text-blue-400">Blockchain Monitor</h1>
          <p className="text-gray-400">Real-time NEAR blockchain block streaming and analytics</p>
        </div>

        {/* API Access Info Toggle */}
        <div className="mb-6">
          <button
            onClick={() => setShowApiInfo(!showApiInfo)}
            className="px-4 py-2 bg-blue-600/20 hover:bg-blue-600/30 border border-blue-500/30 rounded-lg text-blue-300 transition cursor-pointer"
          >
            {showApiInfo ? 'Hide' : 'Show'} API Access Methods
          </button>
        </div>

        {/* API Access Methods */}
        {showApiInfo && (
          <div className="mb-8 bg-gray-900/50 border border-blue-500/20 rounded-xl p-6">
            <h2 className="text-2xl font-bold text-blue-400 mb-4">Access Methods</h2>
            <div className="grid md:grid-cols-3 gap-4">
              <div className="bg-black/30 rounded-lg p-4 border border-blue-500/10">
                <h3 className="text-blue-300 font-semibold mb-2">Server-Sent Events (SSE)</h3>
                <p className="text-gray-400 text-sm mb-3">Real-time streaming via EventSource</p>
                <code className="text-xs text-blue-400 mono block bg-black/50 p-2 rounded">
                  GET /api/stream
                </code>
              </div>
              <div className="bg-black/30 rounded-lg p-4 border border-blue-500/10">
                <h3 className="text-blue-300 font-semibold mb-2">GraphQL</h3>
                <p className="text-gray-400 text-sm mb-3">Query and subscribe to blocks</p>
                <code className="text-xs text-blue-400 mono block bg-black/50 p-2 rounded">
                  POST /api/graphql
                </code>
              </div>
              <div className="bg-black/30 rounded-lg p-4 border border-blue-500/10">
                <h3 className="text-blue-300 font-semibold mb-2">WebSocket</h3>
                <p className="text-gray-400 text-sm mb-3">Bidirectional communication</p>
                <code className="text-xs text-blue-400 mono block bg-black/50 p-2 rounded">
                  WS /api/ws
                </code>
              </div>
            </div>
            <div className="mt-4 space-y-2">
              <div className="bg-black/30 rounded p-3">
                <p className="text-sm text-gray-300 mb-2">
                  <span className="text-blue-400 font-semibold">GraphQL Playground:</span>{' '}
                  <a href={API_ENDPOINTS.graphiql} target="_blank" rel="noopener noreferrer" className="text-blue-400 hover:underline cursor-pointer">
                    {API_ENDPOINTS.graphiql}
                  </a>
                </p>
              </div>
              <div className="bg-black/30 rounded p-3">
                <p className="text-sm text-gray-300">
                  <span className="text-blue-400 font-semibold">Example GraphQL Query:</span>
                </p>
                <pre className="mt-2 text-xs text-gray-300 mono bg-black/50 p-2 rounded overflow-x-auto">
{`{
  recentBlocks(limit: 10) {
    height
    hash
    timestamp
    chunkCount
  }
}`}
                </pre>
              </div>
            </div>
          </div>
        )}

        {/* Metrics Dashboard */}
        <div className="grid grid-cols-1 md:grid-cols-4 gap-4 mb-8">
          <MetricCard label="Blocks Received" value={blocksReceived} />
          <MetricCard label="Avg Chunks/Block" value={avgChunks} />
          <MetricCard label="Blocks/Min" value={blocksPerMin} />
          <MetricCard label="Latest Height" value={latestHeight} mono />
        </div>

        {/* Main Content Grid */}
        <div className="grid grid-cols-1 lg:grid-cols-3 gap-6 mb-8">
          {/* Live Blocks Stream */}
          <div className="lg:col-span-2 bg-gray-900/50 border border-blue-500/20 rounded-2xl p-6">
            <div className="flex items-center gap-3 mb-6">
              <span className="w-4 h-4 bg-blue-500 rounded-full animate-pulse"></span>
              <h2 className="text-2xl font-bold text-blue-400">Live Block Stream</h2>
            </div>
            <div className="space-y-3 max-h-[600px] overflow-y-auto pr-2">
              {blocks.length === 0 ? (
                <div className="text-blue-300/50 text-center py-8">Connecting to stream...</div>
              ) : (
                blocks.map((block, index) => (
                  <BlockItem key={`${block.height}-${index}`} block={block} />
                ))
              )}
            </div>
          </div>

          {/* Analytics Chart */}
          <div className="bg-gray-900/50 border border-blue-500/20 rounded-2xl p-6">
            <h2 className="text-2xl font-bold text-blue-400 mb-6">Block Analytics</h2>
            <div className="relative h-64">
              <Line data={chartData} options={chartOptions} />
            </div>
            <div className="mt-4 space-y-2 text-sm">
              <div className="flex justify-between items-center">
                <span className="text-blue-300/70">Block Rate</span>
                <span className="text-blue-400 font-semibold">{currentRate}</span>
              </div>
              <div className="flex justify-between items-center">
                <span className="text-blue-300/70">Total Chunks</span>
                <span className="text-blue-400 font-semibold">{totalChunks}</span>
              </div>
            </div>
          </div>
        </div>

        {/* Detailed Block Information */}
        <div className="bg-gray-900/50 border border-blue-500/20 rounded-2xl p-6 mb-8">
          <h2 className="text-2xl font-bold text-blue-400 mb-6">Block Details</h2>
          <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4">
            <DetailCard label="Block Height" value={detailHeight} />
            <DetailCard label="Timestamp" value={detailTimestamp} />
            <DetailCard label="Chunks" value={detailChunks} />
            <DetailCard label="Hash" value={detailHash} small />
          </div>
        </div>
      </div>
    </div>
  )
}

function MetricCard({ label, value, mono = false }) {
  return (
    <div className="bg-gray-900/50 border border-blue-500/20 rounded-xl p-6 cursor-pointer hover:border-blue-500/40 transition">
      <div className="text-blue-300/70 text-sm font-medium mb-2">{label}</div>
      <div className={`text-3xl font-bold text-blue-400 ${mono ? 'mono' : ''}`}>{value}</div>
    </div>
  )
}

function BlockItem({ block }) {
  return (
    <a
      href={`https://nearblocks.io/blocks/${block.height}`}
      target="_blank"
      rel="noopener noreferrer"
      className="block bg-gray-800/50 rounded-xl border border-blue-500/20 hover:border-blue-500/40 transition-all hover:scale-[1.02] cursor-pointer p-4"
    >
      <div className="flex items-center justify-between mb-2">
        <div className="flex items-center gap-3">
          <div className="w-3 h-3 bg-blue-500 rounded-full animate-pulse"></div>
          <span className="text-blue-400 font-bold text-lg mono">#{block.height.toLocaleString()}</span>
        </div>
        <div className="text-blue-300/70 text-xs">{block.timestamp.toLocaleTimeString()}</div>
      </div>
      <div className="flex items-center gap-4 text-sm">
        <div className="flex items-center gap-2">
          <span className="text-blue-300/70">Chunks:</span>
          <span className="text-blue-400 font-semibold">{block.chunkCount}</span>
        </div>
        {block.transactionCount > 0 && (
          <div className="flex items-center gap-2">
            <span className="text-blue-300/70">Txs:</span>
            <span className="text-blue-400 font-semibold">{block.transactionCount}</span>
          </div>
        )}
        {block.gasUsed > 0 && (
          <div className="flex items-center gap-2">
            <span className="text-blue-300/70">Gas:</span>
            <span className="text-blue-400 font-semibold mono text-xs">{(block.gasUsed / 1e12).toFixed(2)}T</span>
          </div>
        )}
      </div>
      <div className="text-blue-300/60 mono text-xs break-all mt-2" title={block.fullHash}>
        {block.truncatedHash}
      </div>
    </a>
  )
}

function DetailCard({ label, value, small = false }) {
  return (
    <div className="bg-black/30 rounded-lg p-4 border border-blue-500/10 cursor-pointer hover:border-blue-500/30 transition">
      <div className="text-blue-300/70 text-xs font-medium mb-1">{label}</div>
      <div className={`font-bold text-blue-400 mono ${small ? 'text-sm' : 'text-lg'} break-all`}>
        {value}
      </div>
    </div>
  )
}

export default Dashboard
