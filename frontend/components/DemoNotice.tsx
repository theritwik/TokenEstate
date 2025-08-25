export default function DemoNotice() {
  return (
    <div className="bg-blue-50 border border-blue-200 rounded-lg p-4 mb-6">
      <div className="flex items-start">
        <div className="ml-3">
          <h3 className="text-sm font-medium text-blue-800">
            🎬 Demo Mode Active
          </h3>
          <div className="mt-2 text-sm text-blue-700">
            <p>
              For full blockchain functionality, please{' '}
              <a 
                href="https://chrome.google.com/webstore/detail/keplr/dmkamcknogkgcdfhhbddcghachkejeap"
                target="_blank"
                rel="noopener noreferrer"
                className="underline font-medium hover:text-blue-900"
              >
                install the Keplr wallet extension
              </a>{' '}
              and connect to the Andromeda testnet.
            </p>
            <p className="mt-1">
              Currently showing demo data for presentation purposes.
            </p>
          </div>
        </div>
      </div>
    </div>
  )
}
