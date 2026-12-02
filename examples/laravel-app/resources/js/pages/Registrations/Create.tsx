import { Form, usePage } from '@inertiajs/react';

interface Registration {
    cedula: string;
    ruc: string | null;
    nit: string | null;
}

const fields = [
    { name: 'cedula', label: 'Cédula de Nicaragua', example: '001-251075-0012S' },
    { name: 'ruc', label: 'RUC de Nicaragua (opcional)', example: 'J0310000000001' },
    { name: 'nit', label: 'NIT de Guatemala (opcional)', example: '576937-K' },
] as const;

export default function Create() {
    const registration = usePage().flash.registration as Registration | undefined;

    return (
        <main className="mx-auto flex min-h-screen max-w-md flex-col justify-center gap-6 px-6 py-12 text-zinc-900">
            <h1 className="text-2xl font-semibold">Registro</h1>

            {registration && (
                <dl role="status" className="grid gap-1 rounded-md border border-green-700 p-4 text-sm">
                    {fields.map(
                        ({ name, label }) =>
                            registration[name] && (
                                <div key={name}>
                                    <dt className="font-medium">{label}</dt>
                                    <dd>{registration[name]}</dd>
                                </div>
                            ),
                    )}
                </dl>
            )}

            <Form action="/registrations" method="post" noValidate className="grid gap-5">
                {({ errors, processing }) => (
                    <>
                        {fields.map(({ name, label, example }) => (
                            <div key={name} className="grid gap-1.5">
                                <label htmlFor={name} className="text-sm font-medium">
                                    {label}
                                </label>
                                <input
                                    id={name}
                                    name={name}
                                    autoComplete="off"
                                    aria-invalid={Boolean(errors[name])}
                                    aria-describedby={`${name}-hint`}
                                    className="rounded-md border border-zinc-500 px-3 py-2 aria-invalid:border-red-700"
                                />
                                <p
                                    id={`${name}-hint`}
                                    className={errors[name] ? 'text-sm text-red-700' : 'text-sm text-zinc-600'}
                                >
                                    {errors[name] ?? `Ejemplo: ${example}`}
                                </p>
                            </div>
                        ))}
                        <button
                            disabled={processing}
                            className="rounded-md bg-zinc-900 px-4 py-2.5 font-medium text-white disabled:opacity-60"
                        >
                            {processing ? 'Validando…' : 'Validar'}
                        </button>
                    </>
                )}
            </Form>
        </main>
    );
}
