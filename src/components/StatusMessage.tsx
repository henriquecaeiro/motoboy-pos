interface StatusMessageProps {
  title: string;
  description?: string;
}

export function EmptyState({ title, description }: StatusMessageProps) {
  return (
    <div className="state-box">
      <strong>{title}</strong>
      {description ? <span>{description}</span> : null}
    </div>
  );
}

export function LoadingState({ title = "Carregando dados..." }: Partial<StatusMessageProps>) {
  return (
    <div className="state-box">
      <span className="loader" />
      <strong>{title}</strong>
    </div>
  );
}

export function ErrorState({ title, description }: StatusMessageProps) {
  return (
    <div className="state-box error">
      <strong>{title}</strong>
      {description ? <span>{description}</span> : null}
    </div>
  );
}
