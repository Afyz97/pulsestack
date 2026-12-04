import { type KeyboardEvent, type PointerEvent, useEffect, useId, useMemo, useRef, useState } from 'react';

import { clock, ms } from '@/lib/format';
import type { Bucket } from '@/types';

interface Props {
    series: Bucket[];
    hours: number;
    bucketMinutes: number;
    label: string;
    height?: number;
}

const PAD = { top: 14, right: 12, bottom: 26, left: 52 };

/** Rounds up to 1, 2 or 5 times a power of ten so the axis reads cleanly. */
function niceCeiling(value: number): number {
    const power = 10 ** Math.floor(Math.log10(Math.max(value, 1)));
    return ([1, 2, 5, 10].find((step) => step * power >= value) ?? 10) * power;
}

function useWidth<T extends HTMLElement>() {
    const ref = useRef<T>(null);
    const [width, setWidth] = useState(0);

    useEffect(() => {
        if (!ref.current) return;
        const observer = new ResizeObserver(([entry]) => setWidth(entry.contentRect.width));
        observer.observe(ref.current);
        return () => observer.disconnect();
    }, []);

    return [ref, width] as const;
}

export function LatencyChart({ series, hours, bucketMinutes, label, height = 240 }: Props) {
    const [wrapper, width] = useWidth<HTMLDivElement>();
    const [active, setActive] = useState<number | null>(null);
    const summaryId = useId();

    const chart = useMemo(() => {
        const end = Date.now();
        const start = end - hours * 3_600_000;
        const plotWidth = Math.max(width - PAD.left - PAD.right, 1);
        const plotHeight = height - PAD.top - PAD.bottom;
        const ceiling = niceCeiling(Math.max(100, ...series.map((bucket) => bucket.max_ms ?? bucket.avg_ms ?? 0)));
        const gap = bucketMinutes * 60_000 * 1.5;

        const x = (iso: string) => PAD.left + ((new Date(iso).getTime() - start) / (end - start)) * plotWidth;
        const y = (value: number) => PAD.top + plotHeight - (value / ceiling) * plotHeight;

        // A gap in time (or a bucket where every check failed) breaks the line rather than bridging it.
        const segments: Bucket[][] = [];
        let previous: number | null = null;
        for (const bucket of series) {
            const time = new Date(bucket.at).getTime();
            if (bucket.avg_ms == null) {
                previous = null;
                continue;
            }
            if (previous === null || time - previous > gap) segments.push([]);
            segments[segments.length - 1].push(bucket);
            previous = time;
        }

        const line = segments
            .map((points) =>
                points.map((b, i) => `${i ? 'L' : 'M'}${x(b.at).toFixed(1)},${y(b.avg_ms!).toFixed(1)}`).join(''),
            )
            .join('');

        const band = segments
            .map((points) => {
                const top = points.map(
                    (b, i) => `${i ? 'L' : 'M'}${x(b.at).toFixed(1)},${y(b.max_ms ?? b.avg_ms!).toFixed(1)}`,
                );
                const bottom = [...points].reverse().map((b) => `L${x(b.at).toFixed(1)},${y(b.avg_ms!).toFixed(1)}`);
                return `${top.join('')}${bottom.join('')}Z`;
            })
            .join('');

        const slot = Math.max(2, (bucketMinutes * 60_000 * plotWidth) / (end - start) - 1);
        const steps = plotWidth < 480 ? 2 : 4;
        const ticks = Array.from({ length: steps + 1 }, (_, i) =>
            new Date(start + ((end - start) * i) / steps).toISOString(),
        );
        const levels = [0, ceiling / 2, ceiling];

        // A lone point has no line to draw, so it is marked with a dot instead.
        const isolated = segments.filter((points) => points.length === 1).map(([bucket]) => bucket);

        return { x, y, line, band, isolated, slot, ticks, levels, plotHeight };
    }, [series, hours, bucketMinutes, width, height]);

    const failed = series.reduce((sum, bucket) => sum + bucket.failures, 0);
    const checks = series.reduce((sum, bucket) => sum + bucket.checks, 0);
    const weighted = series.reduce((sum, bucket) => sum + (bucket.avg_ms ?? 0) * (bucket.checks - bucket.failures), 0);
    const average = checks - failed > 0 ? weighted / (checks - failed) : null;
    const focused = active === null ? null : series[active];

    function pick(event: PointerEvent<SVGSVGElement>) {
        if (!series.length) return;
        const left = event.currentTarget.getBoundingClientRect().left;
        const pointer = event.clientX - left;
        let nearest = 0;
        series.forEach((bucket, index) => {
            if (Math.abs(chart.x(bucket.at) - pointer) < Math.abs(chart.x(series[nearest].at) - pointer))
                nearest = index;
        });
        setActive(nearest);
    }

    function step(event: KeyboardEvent<SVGSVGElement>) {
        if (!series.length) return;
        const last = series.length - 1;
        const moves: Record<string, number> = {
            ArrowLeft: Math.max(0, (active ?? last + 1) - 1),
            ArrowRight: Math.min(last, (active ?? -1) + 1),
            Home: 0,
            End: last,
        };
        if (event.key in moves) {
            event.preventDefault();
            setActive(moves[event.key]);
        } else if (event.key === 'Escape') {
            setActive(null);
        }
    }

    const tickLabel = (iso: string) =>
        hours <= 24 ? clock(iso) : new Date(iso).toLocaleDateString(undefined, { month: 'short', day: 'numeric' });

    return (
        <figure className="relative">
            <figcaption id={summaryId} className="sr-only">
                {label}.{' '}
                {checks
                    ? `${checks} checks, ${failed} failed${average === null ? '' : `, averaging ${ms(average)}`}. Use the arrow keys to read each period.`
                    : 'No checks in this period yet.'}
            </figcaption>

            <div ref={wrapper} className="relative">
                {width > 0 && (
                    <svg
                        width={width}
                        height={height}
                        tabIndex={0}
                        role="img"
                        aria-labelledby={summaryId}
                        onPointerMove={pick}
                        onPointerLeave={() => setActive(null)}
                        onKeyDown={step}
                        onBlur={() => setActive(null)}
                        className="block touch-pan-y rounded-lg outline-offset-4"
                    >
                        {chart.levels.map((level) => (
                            <g key={level}>
                                <line
                                    x1={PAD.left}
                                    x2={width - PAD.right}
                                    y1={chart.y(level)}
                                    y2={chart.y(level)}
                                    className="stroke-grid"
                                    strokeDasharray={level ? '2 4' : undefined}
                                />
                                <text
                                    x={PAD.left - 10}
                                    y={chart.y(level)}
                                    dy="0.32em"
                                    textAnchor="end"
                                    className="fill-muted text-axis"
                                >
                                    {ms(level)}
                                </text>
                            </g>
                        ))}

                        {chart.ticks.map((tick, index) => (
                            <text
                                key={tick}
                                x={chart.x(tick)}
                                y={height - 6}
                                textAnchor={index === 0 ? 'start' : index === chart.ticks.length - 1 ? 'end' : 'middle'}
                                className="fill-muted text-axis"
                            >
                                {index === chart.ticks.length - 1 ? 'Now' : tickLabel(tick)}
                            </text>
                        ))}

                        {series
                            .filter((bucket) => bucket.failures > 0)
                            .map((bucket) => (
                                <rect
                                    key={`f-${bucket.at}`}
                                    x={chart.x(bucket.at) - chart.slot / 2}
                                    width={chart.slot}
                                    y={PAD.top}
                                    height={chart.plotHeight}
                                    className="fill-down-soft"
                                />
                            ))}

                        <path d={chart.band} className="fill-signal-soft" />
                        <path
                            key={hours}
                            d={chart.line}
                            pathLength={1}
                            fill="none"
                            strokeWidth={2}
                            strokeLinejoin="round"
                            strokeLinecap="round"
                            className="animate-trace stroke-signal"
                        />
                        {chart.isolated.map((bucket) => (
                            <circle
                                key={`p-${bucket.at}`}
                                cx={chart.x(bucket.at)}
                                cy={chart.y(bucket.avg_ms!)}
                                r={3}
                                className="fill-signal"
                            />
                        ))}

                        {focused && (
                            <g aria-hidden="true">
                                <line
                                    x1={chart.x(focused.at)}
                                    x2={chart.x(focused.at)}
                                    y1={PAD.top}
                                    y2={PAD.top + chart.plotHeight}
                                    className="stroke-ink/30"
                                />
                                {focused.avg_ms != null && (
                                    <circle
                                        cx={chart.x(focused.at)}
                                        cy={chart.y(focused.avg_ms)}
                                        r={4.5}
                                        strokeWidth={2}
                                        className="fill-surface stroke-signal"
                                    />
                                )}
                            </g>
                        )}
                    </svg>
                )}

                {!checks && width > 0 && (
                    <p className="absolute inset-0 grid place-items-center pb-6 text-sm text-muted">
                        No checks in this period yet.
                    </p>
                )}

                {focused && (
                    <Readout
                        bucket={focused}
                        bucketMinutes={bucketMinutes}
                        left={Math.min(Math.max(chart.x(focused.at), 96), width - 96)}
                    />
                )}
            </div>
        </figure>
    );
}

function Readout({ bucket, bucketMinutes, left }: { bucket: Bucket; bucketMinutes: number; left: number }) {
    const end = new Date(new Date(bucket.at).getTime() + bucketMinutes * 60_000).toISOString();

    return (
        <div
            aria-live="polite"
            style={{ left }}
            className="pointer-events-none absolute top-0 w-48 -translate-x-1/2 -translate-y-full rounded-lg border border-line bg-surface px-3 py-2 text-xs shadow-float"
        >
            <p className="font-semibold">
                {clock(bucket.at, bucketMinutes >= 60)} to {clock(end)}
            </p>
            <dl className="mt-1 grid grid-cols-2 gap-x-3 gap-y-0.5 text-muted">
                <dt>Average</dt>
                <dd className="text-right text-ink">{ms(bucket.avg_ms)}</dd>
                <dt>Slowest</dt>
                <dd className="text-right text-ink">{ms(bucket.max_ms)}</dd>
                <dt>Checks</dt>
                <dd className="text-right text-ink">{bucket.checks}</dd>
                <dt>Failed</dt>
                <dd className={`text-right ${bucket.failures ? 'font-semibold text-down' : 'text-ink'}`}>
                    {bucket.failures}
                </dd>
            </dl>
        </div>
    );
}
