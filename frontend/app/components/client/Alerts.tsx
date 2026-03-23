import { Alert } from "@mantine/core";
import { IconExclamationCircle, IconInfoCircle, IconCircleCheck, IconCircleX } from "@tabler/icons-react";

/**
 * Renders the alert and appropriate informaion
 * @param status verification status 
 * @returns Alert component
 */
export const VerificationAlert = (props: {
    status: string
}) => {
    const color = props.status === "VerificationNeeded" ? "gray" :
        props.status === "Verified" ? "green" :
            props.status === "InReview" ? "yellow" : "red";
    const title = props.status === "VerificationNeeded" ? "Verification needed" :
        props.status === "Verified" ? "Succefully verified" :
            props.status === "InReview" ? "Verification is in progress" : "Failed verification";

    const icon = props.status === "VerificationNeeded" ? <IconExclamationCircle aria-label="Exclamation"/> :
        props.status === "Verified" ? <IconCircleCheck aria-label="Done"/> :
            props.status === "InReview" ? <IconInfoCircle aria-label="Information needed"/> : <IconCircleX aria-label="Failed"/>;
    const message = props.status === "VerificationNeeded" ? "Complete the fields below to kick-off the verification process. \
    You will receive your secret after successful verification" :
        props.status === "Verified" ? "You're all operational." :
            props.status === "InReview" ? "Upon completion, you'll be notified by email."
                : "Your verification failed. More details can be found in your email.";
    return (
        <Alert id='verification-alert' variant="light" color={color} title={title} icon={icon}>{message}</Alert>
    )
}