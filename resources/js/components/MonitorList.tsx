import { Link } from '@inertiajs/react';

import { Heartbeat } from '@/components/Heartbeat';
import { StatusDot, toneOf } from '@/components/Status';
import { ago, host, ms, percent } from '@/lib/format';
import type { MonitorRow } from '@/types';

/** Monitors as rows, not cards: the eye scans down the status column and across the heartbeat. */
export function MonitorList({ monitors, showProject = false }: { monitors: MonitorRow[]; showProject?: boolean }) {
    return (
        <ul className="divide-y divide-line overflow-hidden rounded-xl border border-line bg-surface">
            {monitors.map((monitor) => {
                const tone = toneOf(monitor);

                return (
                    <li key={monitor.id} className="group relative transition-colors hover:bg-sunken/60">
                        <div className="grid grid-cols-[auto_1fr_auto] items-center gap-x-4 gap-y-2 px-4 py-3.5 md:grid-cols-[auto_minmax(0,1.4fr)_minmax(0,1fr)_6rem_5.5rem]">
                            <StatusDot tone={tone} />

                            <div className="min-w-0">
                                <Link
                                    href={`/monitors/${monitor.id}`}
                                    className="font-semibold after:absolute after:inset-0"
                                >
                                    {monitor.name}
                                    <span className="sr-only">, {tone}</span>
                                </Link>
                                <p className="truncate text-sm text-muted">
                                    {showProject && monitor.project && (
                                        <span className="text-ink/80">{monitor.project.name} </span>
                                    )}
                                    <span className="font-mono text-xs">{host(monitor.url)}</span>
                                </p>
                            </div>

                            <div className="col-span-3 col-start-1 row-start-2 md:col-span-1 md:col-start-auto md:row-start-auto">
                                <Heartbeat beats={monitor.beats} />
                            </div>

                            <p className="text-right text-sm md:row-start-auto">
                                <span className="block font-semibold">{percent(monitor.uptime_24h)}</span>
                                <span className="text-xs text-muted">uptime 24 h</span>
                            </p>

                            <p className="hidden text-right text-sm md:block">
                                <span className="block font-semibold">
                                    {monitor.is_paused ? 'Paused' : ms(monitor.last_response_ms)}
                                </span>
                                <span className="text-xs text-muted">{ago(monitor.last_checked_at)}</span>
                            </p>
                        </div>
                    </li>
                );
            })}
        </ul>
    );
}
