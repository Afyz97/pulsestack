import { Link } from '@inertiajs/react';

import { ago, clock, duration } from '@/lib/format';
import type { Incident } from '@/types';

/** Incidents on a vertical rail, newest first. Open incidents carry the alarm colour; resolved ones recede. */
export function IncidentList({ incidents, showMonitor = false }: { incidents: Incident[]; showMonitor?: boolean }) {
    if (!incidents.length) {
        return (
            <p className="rounded-xl border border-dashed border-line px-4 py-6 text-sm text-muted">
                No incidents. One opens when a monitor fails its set number of checks in a row, and closes on the next
                successful check.
            </p>
        );
    }

    return (
        <ol className="relative grid gap-5 before:absolute before:top-2 before:bottom-2 before:left-1.5 before:w-px before:bg-line">
            {incidents.map((incident) => {
                const open = incident.resolved_at === null;

                return (
                    <li key={incident.id} className="relative grid gap-1 pl-7">
                        <span
                            aria-hidden="true"
                            className={`absolute top-1.5 left-0 size-3 rounded-full border-2 border-paper ${open ? 'bg-down' : 'bg-muted/50'}`}
                        />
                        <p className="text-sm">
                            {showMonitor && incident.monitor && (
                                <Link
                                    href={`/monitors/${incident.monitor.id}`}
                                    className="font-semibold hover:underline"
                                >
                                    {incident.monitor.name}
                                </Link>
                            )}{' '}
                            <span className={open ? 'font-semibold text-down' : 'text-muted'}>
                                {open
                                    ? `Down for ${duration(incident.started_at, null)}`
                                    : `Down for ${duration(incident.started_at, incident.resolved_at)}, resolved`}
                            </span>
                        </p>
                        <p className="text-sm wrap-break-word text-ink/80">{incident.cause}</p>
                        <p className="text-xs text-muted">
                            <time dateTime={incident.started_at} title={new Date(incident.started_at).toLocaleString()}>
                                Started {ago(incident.started_at)}, {clock(incident.started_at, true)}
                            </time>
                        </p>
                    </li>
                );
            })}
        </ol>
    );
}
