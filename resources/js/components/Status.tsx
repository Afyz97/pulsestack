import type { Monitor } from '@/types';

type Tone = 'up' | 'down' | 'pending' | 'paused';

const labels: Record<Tone, string> = { up: 'Up', down: 'Down', pending: 'Waiting', paused: 'Paused' };

const dot: Record<Tone, string> = {
    up: 'bg-up',
    down: 'bg-down',
    pending: 'bg-pending',
    paused: 'bg-muted',
};

const badge: Record<Tone, string> = {
    up: 'bg-up-soft text-up',
    down: 'bg-down-soft text-down',
    pending: 'bg-pending-soft text-pending',
    paused: 'bg-sunken text-muted',
};

export function toneOf(monitor: Pick<Monitor, 'status' | 'is_paused'>): Tone {
    return monitor.is_paused ? 'paused' : monitor.status;
}

/** A coloured dot. Down monitors pulse so the eye finds them first; colour is never the only signal. */
export function StatusDot({ tone, className = '' }: { tone: Tone; className?: string }) {
    return (
        <span className={`relative inline-flex size-2.5 shrink-0 ${className}`} aria-hidden="true">
            {tone === 'down' && <span className="animate-beat absolute inset-0 rounded-full bg-down opacity-60" />}
            <span className={`relative size-2.5 rounded-full ${dot[tone]}`} />
        </span>
    );
}

export function StatusBadge({ tone }: { tone: Tone }) {
    return (
        <span
            className={`inline-flex items-center gap-1.5 rounded-full px-2.5 py-0.5 text-xs font-semibold ${badge[tone]}`}
        >
            <StatusDot tone={tone} className="scale-75" />
            {labels[tone]}
        </span>
    );
}
