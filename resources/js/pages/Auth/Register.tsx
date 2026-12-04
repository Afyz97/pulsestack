import { Form, Link } from '@inertiajs/react';

import { Input, buttonClass } from '@/components/Field';
import AuthLayout from '@/layouts/AuthLayout';

export default function Register() {
    return (
        <AuthLayout title="Create an account" heading="Start watching your endpoints">
            <Form
                action="/register"
                method="post"
                resetOnError={['password', 'password_confirmation']}
                className="grid gap-5"
            >
                {({ errors, processing }) => (
                    <>
                        <Input label="Name" name="name" autoComplete="name" required autoFocus error={errors.name} />
                        <Input
                            label="Email"
                            name="email"
                            type="email"
                            autoComplete="email"
                            required
                            error={errors.email}
                        />
                        <Input
                            label="Password"
                            name="password"
                            type="password"
                            autoComplete="new-password"
                            required
                            error={errors.password}
                            hint="At least 8 characters."
                        />
                        <Input
                            label="Confirm password"
                            name="password_confirmation"
                            type="password"
                            autoComplete="new-password"
                            required
                            error={errors.password_confirmation}
                        />
                        <button type="submit" disabled={processing} className={buttonClass()}>
                            {processing ? 'Creating account…' : 'Create account'}
                        </button>
                    </>
                )}
            </Form>
            <p className="mt-8 text-sm text-muted">
                Already have an account?{' '}
                <Link href="/login" className="font-semibold text-signal underline-offset-4 hover:underline">
                    Sign in
                </Link>
            </p>
        </AuthLayout>
    );
}
