import { useState } from 'react';

interface Props {
  code: string;
  language?: string;
  maxHeight?: string;
}

export default function CodeBlock({ code, language = 'json', maxHeight = '400px' }: Props) {
  const [copied, setCopied] = useState(false);

  const copy = async () => {
    await navigator.clipboard.writeText(code);
    setCopied(true);
    setTimeout(() => setCopied(false), 2000);
  };

  return (
    <div className="relative rounded-lg overflow-hidden">
      <div className="flex items-center justify-between bg-gray-800 px-3 py-1.5">
        <span className="text-xs text-gray-400 font-mono">{language}</span>
        <button
          onClick={copy}
          className="text-xs text-gray-400 hover:text-white transition-colors"
        >
          {copied ? '✓ copied' : 'copy'}
        </button>
      </div>
      <pre
        className="bg-gray-900 text-gray-100 text-xs font-mono p-4 overflow-auto"
        style={{ maxHeight }}
      >
        {code}
      </pre>
    </div>
  );
}
