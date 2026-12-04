import { clock, ms } from '@/lib/format';
import type { Beat } from '@/types';

const SLOTS = 40;

/** The last checks as a strip of bars: height is response time, colour is outcome, newest on the right. */
export function Heartbeat({ beats }: { beats: Beat[] }) {
    const recent = beats.slice(-SLOTS);
    const slowest = Math.max(1, ...recent.map((beat) => beat.response_time_ms ?? 0));
    const failures = recent.filter((beat) => !beat.is_up).length;
    const summary = recent.length
        ? `Last ${recent.length} checks: ${recent.length - failures} up, ${failures} down`
        : 'No checks yet';

    return (
        <div role="img" aria-label={summary} className="flex h-7 items-end gap-0.5">
            {Array.from({ length: SLOTS - recent.length }, (_, index) => (
                <span key={`empty-${index}`} className="h-1.5 w-1 rounded-full bg-sunken" />
            ))}
            {recent.map((beat) => {
                const height = beat.is_up ? 30 + 70 * ((beat.response_time_ms ?? 0) / slowest) : 100;

                return (
                    <span
                        key={beat.checked_at}
                        title={`${clock(beat.checked_at)}: ${beat.is_up ? ms(beat.response_time_ms) : 'failed'}`}
                        style={{ height: `${height}%` }}
                        className={`w-1 origin-bottom rounded-full transition-transform duration-150 hover:scale-y-110 ${beat.is_up ? 'bg-up/70 hover:bg-up' : 'bg-down'}`}
                    />
                );
            })}
        </div>
    );
}
