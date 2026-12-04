import { Form, Link, router, usePoll } from '@inertiajs/react';
import { useState } from 'react';

import { Input, buttonClass } from '@/components/Field';
import { MonitorList } from '@/components/MonitorList';
import AppLayout from '@/layouts/AppLayout';
import type { MonitorRow, Project } from '@/types';

export default function Show({ project, monitors }: { project: Project; monitors: MonitorRow[] }) {
    usePoll(30_000);
    const [editing, setEditing] = useState(false);

    return (
        <AppLayout title={project.name}>
            <nav aria-label="Breadcrumb" className="text-sm text-muted">
                <Link href="/projects" className="hover:text-ink hover:underline">
                    Projects
                </Link>
            </nav>

            {editing ? (
                <ProjectSettings project={project} onDone={() => setEditing(false)} />
            ) : (
                <header className="mt-2 flex flex-wrap items-end justify-between gap-4">
                    <div className="min-w-0">
                        <h1 className="text-3xl font-extrabold tracking-tight wrap-break-word">{project.name}</h1>
                        {project.description && <p className="mt-2 max-w-2xl text-muted">{project.description}</p>}
                    </div>
                    <div className="flex gap-2">
                        <button type="button" onClick={() => setEditing(true)} className={buttonClass('quiet')}>
                            Edit project
                        </button>
                        <Link href={`/projects/${project.id}/monitors/create`} className={buttonClass()}>
                            Add monitor
                        </Link>
                    </div>
                </header>
            )}

            <section aria-label="Monitors" className="mt-10">
                {monitors.length ? (
                    <MonitorList monitors={monitors} />
                ) : (
                    <div className="rounded-xl border border-dashed border-line px-6 py-10">
                        <p className="font-semibold">This project has no monitors yet.</p>
                        <p className="mt-1 max-w-lg text-muted">
                            Add the URL of a health check or any public page. PulseStack requests it on a schedule and
                            records whether it answered and how fast.
                        </p>
                        <Link href={`/projects/${project.id}/monitors/create`} className={`${buttonClass()} mt-5`}>
                            Add monitor
                        </Link>
                    </div>
                )}
            </section>
        </AppLayout>
    );
}

function ProjectSettings({ project, onDone }: { project: Project; onDone: () => void }) {
    const [confirming, setConfirming] = useState(false);

    return (
        <section aria-label="Edit project" className="mt-4 max-w-xl rounded-xl border border-line bg-surface p-5">
            <Form action={`/projects/${project.id}`} method="put" onSuccess={onDone} className="grid gap-4">
                {({ errors, processing }) => (
                    <>
                        <Input
                            label="Name"
                            name="name"
                            defaultValue={project.name}
                            maxLength={100}
                            required
                            autoFocus
                            error={errors.name}
                        />
                        <Input
                            label="Description"
                            name="description"
                            defaultValue={project.description ?? ''}
                            maxLength={1000}
                            error={errors.description}
                        />
                        <div className="flex flex-wrap gap-2">
                            <button type="submit" disabled={processing} className={buttonClass()}>
                                Save project
                            </button>
                            <button type="button" onClick={onDone} className={buttonClass('quiet')}>
                                Cancel
                            </button>
                            <button
                                type="button"
                                onClick={() =>
                                    confirming ? router.delete(`/projects/${project.id}`) : setConfirming(true)
                                }
                                onBlur={() => setConfirming(false)}
                                className={`${buttonClass('danger')} ml-auto`}
                            >
                                {confirming ? 'Delete project and its monitors' : 'Delete project'}
                            </button>
                        </div>
                    </>
                )}
            </Form>
        </section>
    );
}
