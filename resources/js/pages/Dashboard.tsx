import { Link, usePoll } from '@inertiajs/react';

import { buttonClass } from '@/components/Field';
import { IncidentList } from '@/components/IncidentList';
import { LatencyChart } from '@/components/LatencyChart';
import { MonitorList } from '@/components/MonitorList';
import { StatusDot } from '@/components/Status';
import AppLayout from '@/layouts/AppLayout';
import { ms, percent } from '@/lib/format';
import type { Bucket, Incident, MonitorRow } from '@/types';

interface Props {
    monitors: MonitorRow[];
    incidents: Incident[];
    latency: Bucket[];
    projects: number;
}

function headline(monitors: MonitorRow[], projects: number) {
    const active = monitors.filter((monitor) => !monitor.is_paused);
    const down = active.filter((monitor) => monitor.status === 'down').length;

    if (!monitors.length) {
        return {
            tone: 'paused' as const,
            text: projects ? 'Add a monitor to start watching.' : 'Nothing is being watched yet.',
        };
    }
    if (down) {
        return {
            tone: 'down' as const,
            text: `${down} of ${active.length} monitors ${down === 1 ? 'is' : 'are'} down.`,
        };
    }
    if (!active.length) return { tone: 'paused' as const, text: 'Every monitor is paused.' };
    if (active.every((monitor) => monitor.status === 'pending')) {
        return { tone: 'pending' as const, text: 'Waiting for the first checks.' };
    }
    return {
        tone: 'up' as const,
        text: active.length === 1 ? 'Your monitor is up.' : `All ${active.length} monitors are up.`,
    };
}

export default function Dashboard({ monitors, incidents, latency, projects }: Props) {
    usePoll(15_000);

    const status = headline(monitors, projects);
    const checks = latency.reduce((sum, bucket) => sum + bucket.checks, 0);
    const failures = latency.reduce((sum, bucket) => sum + bucket.failures, 0);
    const successes = checks - failures;
    const average = successes
        ? latency.reduce((sum, bucket) => sum + (bucket.avg_ms ?? 0) * (bucket.checks - bucket.failures), 0) / successes
        : null;
    const paused = monitors.filter((monitor) => monitor.is_paused).length;

    return (
        <AppLayout title="Overview">
            <section aria-labelledby="status" className="animate-rise">
                <div className="flex items-start gap-4">
                    <StatusDot tone={status.tone} className="mt-4 scale-150 sm:mt-6 sm:scale-200" />
                    <div>
                        <h1
                            id="status"
                            className="max-w-3xl text-4xl font-extrabold tracking-tight text-balance sm:text-6xl"
                        >
                            {status.text}
                        </h1>
                        <p className="mt-3 text-muted">
                            {monitors.length
                                ? `Watching ${monitors.length} ${monitors.length === 1 ? 'endpoint' : 'endpoints'} in ${projects} ${projects === 1 ? 'project' : 'projects'}${paused ? `, ${paused} paused` : ''}. This page refreshes every 15 seconds.`
                                : 'Group endpoints into a project, then add the URLs you want checked.'}
                        </p>
                        {!monitors.length && (
                            <Link href="/projects" className={`${buttonClass()} mt-6`}>
                                {projects ? 'Open your projects' : 'Create a project'}
                            </Link>
                        )}
                    </div>
                </div>
            </section>

            {monitors.length > 0 && (
                <>
                    <section
                        aria-label="Last 24 hours"
                        className="mt-10 overflow-hidden rounded-2xl border border-line bg-surface"
                    >
                        <dl className="grid grid-cols-2 divide-line border-b border-line sm:grid-cols-4 sm:divide-x">
                            <Figure
                                label="Uptime, last 24 h"
                                value={checks ? percent(successes / checks) : 'No data'}
                            />
                            <Figure label="Average response" value={ms(average)} />
                            <Figure label="Checks run" value={checks.toLocaleString()} />
                            <Figure label="Failed checks" value={failures.toLocaleString()} alarm={failures > 0} />
                        </dl>
                        <div className="bg-graph px-2 pt-14 pb-3 sm:px-4">
                            <LatencyChart
                                series={latency}
                                hours={24}
                                bucketMinutes={30}
                                label="Response time across all monitors, last 24 hours"
                            />
                        </div>
                    </section>

                    <div className="mt-12 grid gap-12 lg:grid-cols-3">
                        <section aria-labelledby="monitors" className="lg:col-span-2">
                            <div className="mb-4 flex items-baseline justify-between gap-4">
                                <h2 id="monitors" className="text-xl font-bold tracking-tight">
                                    Monitors
                                </h2>
                                <Link href="/projects" className="text-sm font-semibold text-signal hover:underline">
                                    Manage projects
                                </Link>
                            </div>
                            <MonitorList monitors={monitors} showProject />
                        </section>

                        <section aria-labelledby="incidents">
                            <h2 id="incidents" className="mb-4 text-xl font-bold tracking-tight">
                                Incidents
                            </h2>
                            <IncidentList incidents={incidents} showMonitor />
                        </section>
                    </div>
                </>
            )}
        </AppLayout>
    );
}

function Figure({ label, value, alarm = false }: { label: string; value: string; alarm?: boolean }) {
    return (
        <div className="px-5 py-4">
            <dt className="text-sm text-muted">{label}</dt>
            <dd className={`mt-0.5 text-2xl font-bold tracking-tight ${alarm ? 'text-down' : ''}`}>{value}</dd>
        </div>
    );
}
