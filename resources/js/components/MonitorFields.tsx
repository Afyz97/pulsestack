import { Input, Select } from '@/components/Field';
import type { Monitor } from '@/types';

const intervals: [number, string][] = [
    [30, 'Every 30 seconds'],
    [60, 'Every minute'],
    [300, 'Every 5 minutes'],
    [600, 'Every 10 minutes'],
    [1_800, 'Every 30 minutes'],
    [3_600, 'Every hour'],
];

const timeouts: [number, string][] = [
    [5_000, '5 seconds'],
    [10_000, '10 seconds'],
    [20_000, '20 seconds'],
    [30_000, '30 seconds'],
];

const thresholds: [number, string][] = Array.from({ length: 10 }, (_, index) => [
    index + 1,
    index ? `${index + 1} failed checks in a row` : 'The first failed check',
]);

/** Form controls send text; the server expects numbers and a boolean. */
export function monitorPayload(data: Record<string, unknown>) {
    return {
        ...data,
        interval_seconds: Number(data.interval_seconds),
        timeout_ms: Number(data.timeout_ms),
        failure_threshold: Number(data.failure_threshold),
        is_paused: data.is_paused === '1',
    };
}

export function MonitorFields({ monitor, errors }: { monitor?: Monitor; errors: Partial<Record<string, string>> }) {
    return (
        <div className="grid gap-5">
            <Input
                label="Name"
                name="name"
                defaultValue={monitor?.name}
                placeholder="Checkout API"
                maxLength={100}
                required
                autoFocus={!monitor}
                error={errors.name}
            />
            <Input
                label="URL to check"
                name="url"
                type="url"
                inputMode="url"
                defaultValue={monitor?.url}
                placeholder="https://api.example.com/health"
                maxLength={2048}
                required
                className="font-mono"
                error={errors.url}
                hint="A public http or https address. Private networks, localhost and URLs with a username or password are refused."
            />
            <div className="grid gap-5 sm:grid-cols-3">
                <Select
                    label="Check"
                    name="interval_seconds"
                    defaultValue={monitor?.interval_seconds ?? 60}
                    options={intervals}
                    error={errors.interval_seconds}
                />
                <Select
                    label="Give up after"
                    name="timeout_ms"
                    defaultValue={monitor?.timeout_ms ?? 10_000}
                    options={timeouts}
                    error={errors.timeout_ms}
                />
                <Select
                    label="Open an incident after"
                    name="failure_threshold"
                    defaultValue={monitor?.failure_threshold ?? 2}
                    options={thresholds}
                    error={errors.failure_threshold}
                />
            </div>
            <p className="-mt-2 text-sm text-muted">
                Anything other than a 2xx or 3xx response counts as a failure. A connection error is retried once before
                it counts.
            </p>
            {monitor && (
                <label className="flex items-start gap-3 rounded-lg border border-line bg-surface p-3">
                    <input
                        type="checkbox"
                        name="is_paused"
                        value="1"
                        defaultChecked={monitor.is_paused}
                        className="mt-0.5 size-4 accent-signal"
                    />
                    <span>
                        <span className="block text-sm font-semibold">Pause checks</span>
                        <span className="text-sm text-muted">History is kept. No checks run until you resume.</span>
                    </span>
                </label>
            )}
        </div>
    );
}
