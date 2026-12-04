import { type InputHTMLAttributes, type ReactNode, type SelectHTMLAttributes, useId } from 'react';

interface FieldProps {
    label: string;
    error?: string;
    hint?: ReactNode;
    children: (props: {
        id: string;
        'aria-invalid'?: true;
        'aria-describedby'?: string;
        className: string;
    }) => ReactNode;
}

export const control =
    'w-full rounded-lg border border-line bg-surface px-3 py-2 text-ink transition-colors placeholder:text-muted/70 hover:border-muted/60 focus-visible:border-signal focus-visible:outline-none focus-visible:ring-3 focus-visible:ring-signal-soft aria-invalid:border-down';

export function Field({ label, error, hint, children }: FieldProps) {
    const id = useId();
    const described = [hint && `${id}-hint`, error && `${id}-error`].filter(Boolean).join(' ');

    return (
        <div className="grid gap-1.5">
            <label htmlFor={id} className="text-sm font-semibold">
                {label}
            </label>
            {children({
                id,
                className: control,
                ...(error ? { 'aria-invalid': true as const } : {}),
                ...(described ? { 'aria-describedby': described } : {}),
            })}
            {hint && (
                <p id={`${id}-hint`} className="text-sm text-muted">
                    {hint}
                </p>
            )}
            {error && (
                <p id={`${id}-error`} className="text-sm font-medium text-down">
                    {error}
                </p>
            )}
        </div>
    );
}

export function Input({
    label,
    error,
    hint,
    ...input
}: Omit<FieldProps, 'children'> & InputHTMLAttributes<HTMLInputElement>) {
    return (
        <Field label={label} error={error} hint={hint}>
            {(props) => <input {...input} {...props} />}
        </Field>
    );
}

export function Select({
    label,
    error,
    hint,
    options,
    ...select
}: Omit<FieldProps, 'children'> & SelectHTMLAttributes<HTMLSelectElement> & { options: [number | string, string][] }) {
    return (
        <Field label={label} error={error} hint={hint}>
            {(props) => (
                <select {...select} {...props}>
                    {options.map(([value, text]) => (
                        <option key={value} value={value}>
                            {text}
                        </option>
                    ))}
                </select>
            )}
        </Field>
    );
}

const buttons = {
    primary: 'bg-signal text-on-signal hover:brightness-110',
    quiet: 'border border-line bg-surface text-ink hover:bg-sunken',
    danger: 'border border-down/40 bg-surface text-down hover:bg-down-soft',
};

export function buttonClass(kind: keyof typeof buttons = 'primary') {
    return `inline-flex items-center justify-center gap-2 rounded-lg px-4 py-2 text-sm font-semibold transition active:scale-98 disabled:cursor-progress disabled:opacity-60 ${buttons[kind]}`;
}
