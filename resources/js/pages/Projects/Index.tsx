import { Form, Link } from '@inertiajs/react';

import { Input, buttonClass } from '@/components/Field';
import { StatusDot, toneOf } from '@/components/Status';
import AppLayout from '@/layouts/AppLayout';
import type { Project } from '@/types';

export default function Index({ projects }: { projects: Project[] }) {
    return (
        <AppLayout title="Projects">
            <div className="grid gap-12 lg:grid-cols-[minmax(0,1fr)_20rem]">
                <section aria-labelledby="projects">
                    <h1 id="projects" className="text-3xl font-extrabold tracking-tight">
                        Projects
                    </h1>
                    <p className="mt-2 text-muted">A project groups the endpoints behind one product or service.</p>

                    {projects.length ? (
                        <ul className="mt-8 divide-y divide-line overflow-hidden rounded-xl border border-line bg-surface">
                            {projects.map((project) => (
                                <ProjectRow key={project.id} project={project} />
                            ))}
                        </ul>
                    ) : (
                        <p className="mt-8 rounded-xl border border-dashed border-line px-5 py-8 text-muted">
                            You have no projects yet. Create one to start adding monitors.
                        </p>
                    )}
                </section>

                <section
                    aria-labelledby="new-project"
                    className="self-start rounded-xl border border-line bg-surface p-5 lg:sticky lg:top-24"
                >
                    <h2 id="new-project" className="text-lg font-bold tracking-tight">
                        New project
                    </h2>
                    <Form action="/projects" method="post" resetOnSuccess className="mt-4 grid gap-4">
                        {({ errors, processing }) => (
                            <>
                                <Input
                                    label="Name"
                                    name="name"
                                    placeholder="Payments"
                                    maxLength={100}
                                    required
                                    error={errors.name}
                                />
                                <Input
                                    label="Description"
                                    name="description"
                                    placeholder="Optional"
                                    maxLength={1000}
                                    error={errors.description}
                                />
                                <button type="submit" disabled={processing} className={buttonClass()}>
                                    Create project
                                </button>
                            </>
                        )}
                    </Form>
                </section>
            </div>
        </AppLayout>
    );
}

function ProjectRow({ project }: { project: Project }) {
    const monitors = project.monitors ?? [];
    const down = monitors.filter((monitor) => !monitor.is_paused && monitor.status === 'down').length;

    return (
        <li className="relative flex items-center gap-4 px-5 py-4 transition-colors hover:bg-sunken/60">
            <div className="min-w-0 grow">
                <Link href={`/projects/${project.id}`} className="font-semibold after:absolute after:inset-0">
                    {project.name}
                </Link>
                {project.description && <p className="truncate text-sm text-muted">{project.description}</p>}
            </div>

            <div className="flex shrink-0 items-center gap-3 text-sm text-muted">
                <span className="hidden items-center gap-1 sm:flex" aria-hidden="true">
                    {monitors.slice(0, 12).map((monitor) => (
                        <StatusDot key={monitor.id} tone={toneOf(monitor)} />
                    ))}
                </span>
                <span className={down ? 'font-semibold text-down' : ''}>
                    {monitors.length === 0
                        ? 'No monitors'
                        : down
                          ? `${down} of ${monitors.length} down`
                          : `${monitors.length} ${monitors.length === 1 ? 'monitor' : 'monitors'}`}
                </span>
            </div>
        </li>
    );
}
