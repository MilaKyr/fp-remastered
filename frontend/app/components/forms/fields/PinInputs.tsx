import { PinInput, PinInputProps } from "@mantine/core"

/**
 * Pin element for 2FA
 */
const MfaPinInput = ({ length, ...others }: PinInputProps) => {
    return (
        <PinInput
            autoFocus={true}
            type={"number"} length={length} aria-label="Input the code here" oneTimeCode={false} {...others} />
    )
}

/**
 * Pin element for RP's login
 */
const LoginPinInput = ({ length, ...others }: PinInputProps) => {
    return (
        <PinInput
            autoFocus={true}
            length={length} aria-label="Input the code here" oneTimeCode={false}  {...others} />
    )
}

export { MfaPinInput, LoginPinInput }