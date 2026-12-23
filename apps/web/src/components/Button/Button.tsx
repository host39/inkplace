import type { ButtonHTMLAttributes, FC, PropsWithChildren } from "react";

type ButtonVariant = "primary" | "secondary" | "danger" | "icon";

type ButtonProps = {
  variant?: ButtonVariant;
} & ButtonHTMLAttributes<HTMLButtonElement>;

const LABELED =
  "inline-flex h-11 shrink-0 items-center justify-center gap-2 rounded-md border px-3 text-sm font-medium whitespace-nowrap sm:h-8 sm:text-[13px]";

const VARIANT_CLASSES: Record<ButtonVariant, string> = {
  primary: `${LABELED} border-transparent bg-accent text-on-accent hover:bg-accent-hover`,
  secondary: `${LABELED} border-line bg-surface text-ink hover:bg-hover`,
  danger: `${LABELED} border-transparent bg-danger text-surface hover:opacity-90`,
  icon: "inline-flex size-9 shrink-0 items-center justify-center rounded-md hover:bg-hover sm:size-8",
};

const Button: FC<PropsWithChildren<ButtonProps>> = ({
  children,
  className = "",
  variant = "primary",
  type = "button",
  ...rest
}) => (
  <button
    type={type}
    className={`${VARIANT_CLASSES[variant]} disabled:opacity-60 ${className}`}
    {...rest}
  >
    {children}
  </button>
);

export default Button;
