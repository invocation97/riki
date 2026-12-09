import { Button } from '@astryxdesign/core/Button';

interface Props {
    label: string;
    processing: boolean;
}

export default function SubmitButton({ label, processing }: Props) {
    return <Button type="submit" variant="primary" size="lg" width="100%" label={label} isLoading={processing} />;
}
