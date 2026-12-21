import { platform, signal, Text, View, windowSize } from "nsh";
import {
  Alert,
  Avatar,
  Badge,
  Button,
  Card,
  CardContent,
  CardDescription,
  CardFooter,
  CardHeader,
  CardTitle,
  Checkbox,
  Field,
  FieldGroup,
  Input,
  Progress,
  Separator,
  showToast,
  Stat,
  StatusLine,
  Stepper,
} from "nsh-glyph";

function BrandHeader() {
  return (
    <View class="flex w-full flex-row items-center gap-2">
      <Avatar fallback="N" alt="Northstar" />
      <View class="flex min-w-0 flex-1 flex-col gap-0.5">
        <Text class="font-mono text-[11px] font-bold text-foreground">
          NORTHSTAR
        </Text>
        <Text class="font-mono text-[11px] text-muted-foreground">
          OPERATIONS WORKSPACE
        </Text>
      </View>
      <Badge label="Secure" variant="outline" />
    </View>
  );
}

function AuthDivider(props: { label: string }) {
  return (
    <View class="flex w-full flex-row items-center gap-3">
      <Separator class="flex-1" />
      <Text class="font-mono text-[11px] font-bold text-muted-foreground">
        {props.label}
      </Text>
      <Separator class="flex-1" />
    </View>
  );
}

function emailLooksValid(value: string) {
  const trimmed = value.trim();
  return /^[^@\s]+@[^@\s]+\.[^@\s]+$/.test(trimmed);
}

function authFrameClass(terminal: boolean) {
  return terminal
    ? "flex w-full flex-col bg-background p-2 font-mono text-foreground"
    : "flex min-h-[760px] w-full items-center justify-center bg-background p-4 font-mono text-foreground md:p-8";
}

function authGridClass(terminal: boolean, split: boolean) {
  if (!terminal) {
    return "grid w-full max-w-5xl grid-cols-1 overflow-hidden border border-border bg-card lg:grid-cols-2";
  }
  return `grid w-full grid-cols-1 overflow-hidden border border-border bg-card ${
    split ? "grid-cols-2" : ""
  }`;
}

function authFormClass(terminal: boolean) {
  return terminal
    ? "flex flex-col gap-3 p-3"
    : "flex flex-col gap-5 p-6 md:p-8";
}

function authContextClass(terminal: boolean, split: boolean) {
  if (!terminal) {
    return "flex flex-col justify-between gap-6 border-t border-border bg-muted p-6 text-foreground md:p-8 lg:border-l lg:border-t-0";
  }
  return `flex flex-col gap-3 bg-muted p-3 text-foreground ${
    split ? "border-l border-border" : "border-t border-border"
  }`;
}

export function LoginBlock(props: { onSwitch?: () => void }) {
  const email = signal("");
  const password = signal("");
  const remember = signal(true);
  const submitted = signal(false);
  const terminal = platform.idiom === "terminal";
  const split = () => terminal && windowSize().width >= 1200;
  const emailError = () => (submitted() && !emailLooksValid(email()) ? "Enter a valid work email." : null);
  const passwordError = () => (submitted() && !password() ? "Enter your password." : null);

  const submit = () => {
    submitted.set(true);
    if (!emailLooksValid(email()) || !password()) {
      showToast("Missing credentials", "Enter a work email and password to continue.", "warning");
      return;
    }
    showToast("Signed in", "Opening the Northstar workspace.", "success");
  };

  return (
    <View class={authFrameClass(terminal)}>
      <View class={authGridClass(terminal, split())}>
        <View class={authFormClass(terminal)}>
          <BrandHeader />
          <View class="flex flex-col gap-1.5">
            <Text class="font-mono text-[11px] font-bold text-muted-foreground">
              AUTH / SIGN IN
            </Text>
            <Text
              role="header"
              accessibilityLevel={1}
              class={
                terminal
                  ? "font-mono text-base font-bold text-foreground"
                  : "font-display text-2xl font-bold tracking-tight text-foreground"
              }
            >
              Welcome back
            </Text>
            <Text class="max-w-md font-mono text-xs leading-relaxed text-muted-foreground">
              Sign in to manage revenue, projects and workspace health.
            </Text>
          </View>

          <View
            class={
              terminal
                ? "grid w-full grid-cols-1 gap-1"
                : "grid w-full grid-cols-1 gap-2 sm:grid-cols-2"
            }
          >
            <Button
              label="Continue with GitHub"
              variant="outline"
              icon="code"
              class="w-full"
              size={terminal ? "xs" : undefined}
              onPress={() => showToast("GitHub", "Continuing with your GitHub account.", "info")}
            />
            <Button
              label="Continue with Google"
              variant="outline"
              icon="cloud"
              class="w-full"
              size={terminal ? "xs" : undefined}
              onPress={() => showToast("Google", "Continuing with your Google account.", "info")}
            />
          </View>

          <AuthDivider label="Or continue with email" />

          <FieldGroup>
            <Field label="Work email" error={emailError()}>
              <Input
                value={email()}
                placeholder="you@company.com"
                autoFill="email"
                accessibilityLabel="Work email"
                invalid={emailError() !== null}
                onChange={(event) => email.set(event.value)}
                onSubmit={submit}
              />
            </Field>
            <Field label="Password" error={passwordError()}>
              <Input
                value={password()}
                placeholder="••••••••"
                masked
                autoFill="password"
                accessibilityLabel="Password"
                invalid={passwordError() !== null}
                onChange={(event) => password.set(event.value)}
                onSubmit={submit}
              />
            </Field>
          </FieldGroup>

          <View class="flex w-full flex-row flex-wrap items-center gap-2">
            <Checkbox
              label="Remember this device"
              checked={remember()}
              onCheckedChange={(event) => remember.set(event.checked)}
            />
            <View class="flex-1" />
            <Button
              label="Forgot password?"
              variant="link"
              size="xs"
              onPress={() =>
                showToast("Password reset", "Enter your work email and we will send a reset link.", "info")
              }
            />
          </View>

          <Button
            label="Sign in"
            class="w-full"
            size={terminal ? "sm" : undefined}
            onPress={submit}
          />

          <View class="flex w-full flex-row flex-wrap items-center justify-center gap-1">
            <Text class="font-mono text-xs text-muted-foreground">
              New to Northstar?
            </Text>
            <Button
              label="Create an account"
              variant="link"
              size="xs"
              onPress={() =>
                props.onSwitch
                  ? props.onSwitch()
                  : showToast("Create account", "Switch to the Sign Up block.", "info")
              }
            />
          </View>
        </View>

        <View class={authContextClass(terminal, split())}>
          <View class="flex flex-col gap-3">
            <Badge label="Operations terminal" variant="outline" />
            <Text
              role="header"
              accessibilityLevel={2}
              class={
                terminal
                  ? "font-mono text-sm font-bold text-foreground"
                  : "font-display text-2xl font-bold tracking-tight text-foreground"
              }
            >
              Run your SaaS from one command line.
            </Text>
            <Text class="max-w-md font-mono text-xs leading-relaxed text-muted-foreground">
              Revenue, subscriptions, incidents and customer health stay in one terminal-native workspace.
            </Text>
          </View>

          <Card class="w-full">
            <CardHeader action={<Badge label="Live" variant="accent" dot />}>
              <CardTitle text="Service health" />
              <CardDescription text="Live edge telemetry from the workspace." />
            </CardHeader>
            <CardContent>
              <View class="flex w-full flex-col gap-4">
                <Stat
                  label="Uptime"
                  value="99.99"
                  unit="%"
                  tone="accent"
                  display="matrix"
                />
                <Progress value={99} accessibilityLabel="Service uptime" />
                <View class="flex flex-col gap-2">
                  <StatusLine label="API" value="Operational" tone="success" />
                  <StatusLine label="Billing" value="Operational" tone="success" />
                  <StatusLine label="Webhooks" value="Degraded" tone="warning" />
                </View>
              </View>
            </CardContent>
            <CardFooter>
              <View class="flex w-full flex-row flex-wrap items-center justify-between gap-2">
                <Text class="font-mono text-[11px] leading-relaxed text-muted-foreground">
                  Northstar · edge cluster eu-west
                </Text>
                <Badge label="Synced" variant="secondary" />
              </View>
            </CardFooter>
          </Card>

          <View class="flex flex-row items-start gap-3 border-t border-border pt-4">
            <Avatar fallback="MC" alt="Mina Chen" />
            <View class="flex min-w-0 flex-1 flex-col gap-1">
              <Text class="font-mono text-xs leading-relaxed text-foreground">
                “We replaced five console tabs with one Northstar workspace.”
              </Text>
              <Text class="font-mono text-[11px] leading-relaxed text-muted-foreground">
                Mina Chen · Head of Ops, Helix
              </Text>
            </View>
          </View>
        </View>
      </View>
    </View>
  );
}

export function SignupBlock(props: { onSwitch?: () => void }) {
  const name = signal("");
  const email = signal("");
  const password = signal("");
  const accepted = signal(false);
  const submitted = signal(false);
  const terminal = platform.idiom === "terminal";
  const split = () => terminal && windowSize().width >= 1200;
  const emailError = () => (submitted() && !emailLooksValid(email()) ? "Enter a valid work email." : null);
  const passwordError = () => {
    if (!submitted()) return null;
    if (password().length < 8) return "Use at least 8 characters.";
    if (!/\d/.test(password())) return "Include at least one number.";
    return null;
  };
  const acceptedError = () => (submitted() && !accepted() ? "Accept the Terms and Privacy Policy." : null);

  const submit = () => {
    submitted.set(true);
    if (!name().trim() || !emailLooksValid(email()) || passwordError() || password().length < 8 || !/\d/.test(password())) {
      showToast("Complete the form", "Check the highlighted fields to continue.", "warning");
      return;
    }
    if (!accepted()) {
      showToast("Terms required", "Accept the Terms and Privacy Policy to continue.", "warning");
      return;
    }
    showToast("Workspace ready", "Your 14-day Pro trial has started.", "success");
  };

  return (
    <View class={authFrameClass(terminal)}>
      <View class={authGridClass(terminal, split())}>
        <View class={authFormClass(terminal)}>
          <BrandHeader />
          <View class="flex flex-col gap-1.5">
            <Text class="font-mono text-[11px] font-bold text-muted-foreground">
              AUTH / CREATE ACCOUNT
            </Text>
            <Text
              role="header"
              accessibilityLevel={1}
              class={
                terminal
                  ? "font-mono text-base font-bold text-foreground"
                  : "font-display text-2xl font-bold tracking-tight text-foreground"
              }
            >
              Create your workspace
            </Text>
            <Text class="max-w-md font-mono text-xs leading-relaxed text-muted-foreground">
              Start a 14-day Pro trial. No credit card required.
            </Text>
          </View>

          <View
            class={
              terminal
                ? "grid w-full grid-cols-1 gap-1"
                : "grid w-full grid-cols-1 gap-2 sm:grid-cols-2"
            }
          >
            <Button
              label="Continue with GitHub"
              variant="outline"
              icon="code"
              class="w-full"
              size={terminal ? "xs" : undefined}
              onPress={() => showToast("GitHub", "Continuing with your GitHub account.", "info")}
            />
            <Button
              label="Continue with Google"
              variant="outline"
              icon="cloud"
              class="w-full"
              size={terminal ? "xs" : undefined}
              onPress={() => showToast("Google", "Continuing with your Google account.", "info")}
            />
          </View>

          <AuthDivider label="Or sign up with email" />

          <FieldGroup>
            <Field label="Full name" error={submitted() && !name().trim() ? "Enter your full name." : null}>
              <Input
                value={name()}
                placeholder="Avery Lin"
                autoFill="name"
                accessibilityLabel="Full name"
                invalid={submitted() && !name().trim()}
                onChange={(event) => name.set(event.value)}
                onSubmit={submit}
              />
            </Field>
            <Field label="Work email" error={emailError()}>
              <Input
                value={email()}
                placeholder="you@company.com"
                autoFill="email"
                accessibilityLabel="Work email"
                invalid={emailError() !== null}
                onChange={(event) => email.set(event.value)}
                onSubmit={submit}
              />
            </Field>
            <Field label="Password" description="At least 8 characters with a number." error={passwordError()}>
              <Input
                value={password()}
                placeholder="••••••••"
                masked
                autoFill="newPassword"
                accessibilityLabel="Password"
                invalid={passwordError() !== null}
                onChange={(event) => password.set(event.value)}
                onSubmit={submit}
              />
            </Field>
          </FieldGroup>

          <View class="flex flex-col gap-1">
            <Checkbox
              label="I agree to the Terms and Privacy Policy"
              checked={accepted()}
              invalid={acceptedError() !== null}
              onCheckedChange={(event) => accepted.set(event.checked)}
            />
            {acceptedError() ? (
              <Text class="font-mono text-xs font-bold text-destructive">
                {acceptedError()}
              </Text>
            ) : null}
          </View>

          <Button
            label="Create account"
            class="w-full"
            size={terminal ? "sm" : undefined}
            onPress={submit}
          />

          <View class="flex w-full flex-row flex-wrap items-center justify-center gap-1">
            <Text class="font-mono text-xs text-muted-foreground">
              Already have an account?
            </Text>
            <Button
              label="Sign in"
              variant="link"
              size="xs"
              onPress={() =>
                props.onSwitch
                  ? props.onSwitch()
                  : showToast("Sign in", "Switch to the Login block.", "info")
              }
            />
          </View>
        </View>

        <View class={authContextClass(terminal, split())}>
          <View class="flex flex-col gap-3">
            <Badge label="Onboarding / 02 of 03" variant="outline" />
            <Text
              role="header"
              accessibilityLevel={2}
              class={
                terminal
                  ? "font-mono text-sm font-bold text-foreground"
                  : "font-display text-2xl font-bold tracking-tight text-foreground"
              }
            >
              From zero to production in minutes.
            </Text>
            <Text class="max-w-md font-mono text-xs leading-relaxed text-muted-foreground">
              Bring your stack online, invite the team and connect live data with guided setup.
            </Text>
          </View>

          <Card class="w-full">
            <CardHeader action={<Badge label="Ready" variant="secondary" />}>
              <CardTitle text="Launch sequence" />
              <CardDescription text="Three steps from empty workspace to live signal." />
            </CardHeader>
            <CardContent>
              <View class="flex w-full flex-col gap-4">
                <Stepper
                  steps={["Workspace", "Invite team", "Connect data"]}
                  current={1}
                  orientation={terminal ? "vertical" : "horizontal"}
                />
                <View class="flex flex-row flex-wrap items-center gap-2">
                  <Badge label="14-day trial" variant="accent" />
                  <Badge label="SOC 2 ready" variant="outline" />
                </View>
              </View>
            </CardContent>
            <CardFooter>
              <Text class="font-mono text-[11px] leading-relaxed text-muted-foreground">
                Northstar · onboarding preview
              </Text>
            </CardFooter>
          </Card>

          <Alert title="No credit card required" tone="info">
            <Text>
              Keep the workspace after the trial or export every record at any time.
            </Text>
          </Alert>

          <View class="flex flex-row items-start gap-3 border-t border-border pt-4">
            <Avatar fallback="SL" alt="Samir Lahlou" />
            <View class="flex min-w-0 flex-1 flex-col gap-1">
              <Text class="font-mono text-xs leading-relaxed text-foreground">
                “Setup took an afternoon, and the whole team was live before dinner.”
              </Text>
              <Text class="font-mono text-[11px] leading-relaxed text-muted-foreground">
                Samir Lahlou · Founder, Orbit
              </Text>
            </View>
          </View>
        </View>
      </View>
    </View>
  );
}
