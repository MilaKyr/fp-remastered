import { Stack, Progress, Group, Text } from "@mantine/core";
import { ZXCVBNResult } from "zxcvbn";

// Color options for password strngth
const STRENGTH_COLORS = ["red", "orange", "yellow", "teal", "green"];

/**
 * Component that shows the strength of the password
 * @param passwordStrength ZXCVBNResult
 * @returns 
 */
const PasswordStrength = (props: { passwordStrength: ZXCVBNResult | undefined }) => {

    // if strength is unknown, return null
    if (!props.passwordStrength) return null;

    return (
        <Stack>
            <Group grow gap={5} mt="xs">
                <Progress
                    aria-label="Password strength 0"
                    size="xs"
                    color={STRENGTH_COLORS[props.passwordStrength.score]}
                    value={props.passwordStrength.score >= 0 ? 100 : 0}
                    transitionDuration={0}
                />
                <Progress
                    aria-label="Password strength 1"
                    size="xs"
                    color={STRENGTH_COLORS[props.passwordStrength.score]} transitionDuration={0} value={props.passwordStrength.score >= 1 ? 100 : 0} />
                <Progress
                    aria-label="Password strength 2"
                    size="xs"
                    color={STRENGTH_COLORS[props.passwordStrength.score]} transitionDuration={0} value={props.passwordStrength.score >= 2 ? 100 : 0} />
                <Progress size="xs"
                    aria-label="Password strength 3"
                    color={STRENGTH_COLORS[props.passwordStrength.score]} transitionDuration={0} value={props.passwordStrength.score >= 3 ? 100 : 0} />
                <Progress size="xs"
                    aria-label="Password strength 4"
                    color={STRENGTH_COLORS[props.passwordStrength.score]} transitionDuration={0} value={props.passwordStrength.score >= 4 ? 100 : 0} />
            </Group>
            <Text c={STRENGTH_COLORS[props.passwordStrength.score]} size="sm">It will take {props.passwordStrength.crack_times_display.online_throttling_100_per_hour} to crack the password</Text>
        </Stack>
    )
}

export { PasswordStrength };