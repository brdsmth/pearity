import { useState } from 'react';
import { Step } from '../api/client';
import { truncateHash } from '../utils/format';

interface Props {
  steps: Step[];
  onSelectStep: (step: Step) => void;
  selectedStepId?: string;
}

function StepNode({ step, steps, depth, onSelect, selectedId }: {
  step: Step; steps: Step[]; depth: number;
  onSelect: (s: Step) => void; selectedId?: string;
}) {
  const [open, setOpen] = useState(depth === 0);
  const children = steps.filter(s => step.children.includes(s.id));
  const isSelected = step.id === selectedId;

  const icon = step.step_type === 'model_call' ? '🤖' : step.step_type === 'tool_call' ? '🔧' : '⚙';
  const typeColor = step.step_type === 'model_call'
    ? 'text-purple-600 dark:text-purple-400'
    : step.step_type === 'tool_call'
    ? 'text-amber-600 dark:text-amber-400'
    : 'text-gray-500';

  return (
    <div>
      <div
        className={`flex items-center gap-1.5 py-1 px-2 rounded cursor-pointer text-sm hover:bg-gray-100 dark:hover:bg-gray-800 transition-colors ${
          isSelected ? 'bg-blue-50 dark:bg-blue-900/30' : ''
        }`}
        style={{ paddingLeft: `${8 + depth * 20}px` }}
        onClick={() => onSelect(step)}
      >
        {children.length > 0 ? (
          <button
            onClick={e => { e.stopPropagation(); setOpen(o => !o); }}
            className="w-4 text-gray-400 hover:text-gray-600 dark:hover:text-gray-200"
          >
            {open ? '▾' : '▸'}
          </button>
        ) : (
          <span className="w-4" />
        )}
        <span>{icon}</span>
        <span className={`font-mono text-xs ${typeColor}`}>{step.step_type}</span>
        <span className="text-gray-700 dark:text-gray-300 truncate max-w-xs">{step.name.replace(/^[^:]+:/, '')}</span>
        <span className="ml-auto font-mono text-xs text-gray-400" title={step.id}>{truncateHash(step.id)}</span>
        {step.model_call && (
          <span className="text-xs text-gray-400">{step.model_call.usage.total_tokens}t</span>
        )}
      </div>
      {open && children.map(child => (
        <StepNode key={child.id} step={child} steps={steps} depth={depth + 1} onSelect={onSelect} selectedId={selectedId} />
      ))}
    </div>
  );
}

export default function StepTree({ steps, onSelectStep, selectedStepId }: Props) {
  // Root steps: not a child of any other step
  const childIds = new Set(steps.flatMap(s => s.children));
  const roots = steps.filter(s => !childIds.has(s.id));

  if (steps.length === 0) {
    return <p className="text-sm text-gray-400 py-4">No steps recorded.</p>;
  }

  return (
    <div className="rounded-lg border border-gray-200 dark:border-gray-800 bg-white dark:bg-gray-900 py-1">
      {roots.map(step => (
        <StepNode key={step.id} step={step} steps={steps} depth={0} onSelect={onSelectStep} selectedId={selectedStepId} />
      ))}
    </div>
  );
}
