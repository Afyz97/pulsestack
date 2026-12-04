import { Link, usePoll } from '@inertiajs/react';
import { type KeyboardEvent, useRef, useState } from 'react';

import { buttonClass } from '@/components/Field';
import { IncidentList } from '@/components/IncidentList';
import { LatencyChart } from '@/components/LatencyChart';
import { StatusBadge, toneOf } from '@/components/Status';
import AppLayout from '@/layouts/AppLayout';
import { ago, clock, every, ms, percent } from '@/lib/format';
import type { Bucket, Check, Incident, Monitor, Project } from '@/types';

type Range = '24h' | '7d' | '30d';

interface Props {
    monitor: Monitor;
    project: Project;
    range: Range;
    series: Bucket[];
    uptime: Record<Range, number | null>;
    checks: Check[];
    incidents: Incident[];
}

const ranges: { value: Range; label: string; hours: number; bucket: number }[] = [
    { value: '24h', label: '24 hours', hours: 24, bucket: 10 },
    { value: '7d', label: '7 days', hours: 168, bucket: 60 },
    { value: '30d', label: '30 days', hours: 720, bucket: 240 },
];

export default function Show({ monitor, project, range, series, uptime, checks, incidents }: Props) {
    usePoll(15_000);

    const current = ranges.find((option) => option.value === range) ?? ranges[0];
    const tone = toneOf(monitor);

    return (
        <AppLayout title={monitor.name}>
            <nav aria-label="Breadcrumb" className="text-sm text-muted">
                <Link href={`/projects/${project.id}`} className="hover:text-ink hover:underline">
                    {project.name}
                </Link>
            </nav>

            <header className="mt-2 flex flex-wrap items-start justify-between gap-4">
                <div className="min-w-0">
                    <div className="flex flex-wrap items-center gap-3">
                        <h1 className="text-3xl font-extrabold tracking-tight wrap-break-word">{monitor.name}</h1>
                        <StatusBadge tone={tone} />
                    </div>
                    <a
                        href={monitor.url}
                        target="_blank"
                        rel="noreferrer noopener"
                        className="mt-1 block font-mono text-sm break-all text-muted hover:text-signal hover:underline"
                    >
                        {monitor.url}
                    </a>
                    <p className="mt-3 text-sm text-muted">
                        {monitor.is_paused
                            ? 'Paused. No checks are running.'
                            : `Checked ${every(monitor.interval_seconds)}, last ${ago(monitor.last_checked_at)}. An incident opens after ${monitor.failure_threshold} failed ${monitor.failure_threshold === 1 ? 'check' : 'checks in a row'}.`}
                    </p>
                </div>
                <Link href={`/monitors/${monitor.id}/edit`} className={buttonClass('quiet')}>
                    Edit monitor
                </Link>
            </header>

            <dl className="mt-8 grid grid-cols-2 gap-px overflow-hidden rounded-xl border border-line bg-line sm:grid-cols-4">
                {ranges.map((option) => (
                    <div key={option.value} className="bg-surface px-5 py-4">
                        <dt className="text-sm text-muted">Uptime, {option.label}</dt>
                        <dd className="mt-0.5 text-2xl font-bold tracking-tight">{percent(uptime[option.value])}</dd>
                    </div>
                ))}
                <div className="bg-surface px-5 py-4">
                    <dt className="text-sm text-muted">Last response</dt>
                    <dd className="mt-0.5 text-2xl font-bold tracking-tight">{ms(monitor.last_response_ms)}</dd>
                </div>
            </dl>

            <section
                aria-labelledby="response"
                className="mt-10 overflow-hidden rounded-2xl border border-line bg-surface"
            >
                <div className="flex flex-wrap items-center justify-between gap-3 border-b border-line px-5 py-3">
                    <h2 id="response" className="font-bold tracking-tight">
                        Response time
                    </h2>
                    <div role="group" aria-label="Time range" className="flex rounded-lg bg-sunken p-0.5">
                        {ranges.map((option) => (
                            <Link
                                key={option.value}
                                href={`/monitors/${monitor.id}?range=${option.value}`}
                                preserveScroll
                                preserveState
                                replace
                                aria-current={option.value === range ? 'true' : undefined}
                                className="rounded-md px-3 py-1 text-sm font-medium text-muted transition-colors hover:text-ink aria-current:bg-surface aria-current:text-ink aria-current:shadow-sm"
                            >
                                {option.label}
                            </Link>
                        ))}
                    </div>
                </div>
                <div className="bg-graph px-2 pt-14 pb-3 sm:px-4">
                    <LatencyChart
                        series={series}
                        hours={current.hours}
                        bucketMinutes={current.bucket}
                        label={`Response time, last ${current.label}`}
                    />
                </div>
            </section>

            <div className="mt-12 grid gap-12 lg:grid-cols-3">
                <section aria-labelledby="checks" className="lg:col-span-2">
                    <h2 id="checks" className="mb-4 text-xl font-bold tracking-tight">
                        Latest checks
                    </h2>
                    <CheckTimeline checks={checks} />
                </section>
                <section aria-labelledby="incidents">
                    <h2 id="incidents" className="mb-4 text-xl font-bold tracking-tight">
                        Incidents
                    </h2>
                    <IncidentList incidents={incidents} />
                </section>
            </div>
        </AppLayout>
    );
}

/** Each check is a bar you can point at or arrow through; the panel below explains the one selected. */
function CheckTimeline({ checks }: { checks: Check[] }) {
    const ordered = [...checks].reverse();
    const [selectedId, setSelectedId] = useState<number | null>(null);
    const bars = useRef<(HTMLButtonElement | null)[]>([]);

    if (!ordered.length) {
        return (
            <p className="rounded-xl border border-dashed border-line px-4 py-6 text-sm text-muted">
                No checks yet. Results appear here as soon as the first one runs.
            </p>
        );
    }

    const selected = ordered.find((check) => check.id === selectedId) ?? ordered[ordered.length - 1];
    const position = ordered.indexOf(selected);
    const slowest = Math.max(1, ...ordered.map((check) => check.response_time_ms ?? 0));

    function move(event: KeyboardEvent) {
        const targets: Record<string, number> = {
            ArrowLeft: position - 1,
            ArrowRight: position + 1,
            Home: 0,
            End: ordered.length - 1,
        };
        const target = targets[event.key];
        if (target === undefined || target < 0 || target >= ordered.length) return;
        event.preventDefault();
        setSelectedId(ordered[target].id);
        bars.current[target]?.focus();
    }

    return (
        <div className="rounded-xl border border-line bg-surface">
            <div
                role="listbox"
                aria-label="Latest checks, oldest to newest"
                aria-orientation="horizontal"
                onKeyDown={move}
                className="flex h-28 items-end gap-0.5 px-4 pt-4"
            >
                {ordered.map((check, i) => {
                    const height = check.is_up ? 12 + 88 * ((check.response_time_ms ?? 0) / slowest) : 100;
                    const isSelected = check.id === selected.id;

                    return (
                        <button
                            key={check.id}
                            ref={(element) => {
                                bars.current[i] = element;
                            }}
                            type="button"
                            role="option"
                            aria-selected={isSelected}
                            aria-label={`${clock(check.checked_at, true)}, ${check.is_up ? `up, ${ms(check.response_time_ms)}` : 'failed'}`}
                            tabIndex={isSelected ? 0 : -1}
                            onClick={() => setSelectedId(check.id)}
                            onPointerEnter={() => setSelectedId(check.id)}
                            className="group flex h-full min-w-1 flex-1 items-end focus-visible:outline-offset-1"
                        >
                            <span
                                style={{ height: `${height}%` }}
                                className={`w-full rounded-sm transition-opacity duration-150 ${
                                    check.is_up ? 'bg-signal' : 'bg-down'
                                } ${isSelected ? 'opacity-100' : 'opacity-45 group-hover:opacity-70'}`}
                            />
                        </button>
                    );
                })}
            </div>

            <dl
                aria-live="polite"
                className="grid grid-cols-2 gap-x-6 gap-y-3 border-t border-line px-5 py-4 text-sm sm:grid-cols-4"
            >
                <div>
                    <dt className="text-muted">Checked</dt>
                    <dd className="font-semibold">
                        <time dateTime={selected.checked_at}>{clock(selected.checked_at, true)}</time>
                    </dd>
                </div>
                <div>
                    <dt className="text-muted">Result</dt>
                    <dd className={`font-semibold ${selected.is_up ? 'text-up' : 'text-down'}`}>
                        {selected.is_up ? 'Up' : 'Failed'}
                    </dd>
                </div>
                <div>
                    <dt className="text-muted">Status code</dt>
                    <dd className="font-semibold">{selected.status_code ?? 'No response'}</dd>
                </div>
                <div>
                    <dt className="text-muted">Response time</dt>
                    <dd className="font-semibold">{ms(selected.response_time_ms)}</dd>
                </div>
                {selected.error && (
                    <div className="col-span-full">
                        <dt className="text-muted">What went wrong</dt>
                        <dd className="font-medium wrap-break-word text-down">{selected.error}</dd>
                    </div>
                )}
            </dl>
        </div>
    );
}
