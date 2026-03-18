import { PinInput, PinInputProps } from "@mantine/core"
import { UseFormReturnType } from "@mantine/form"


const MfaPinInput = ({ length, ...others }: PinInputProps) => {
    return (
        <PinInput
            autoFocus={true}
            type={"number"} length={length} aria-label="Input the code here" oneTimeCode={false} {...others} />
    )
}

const LoginPinInput = ({ length, ...others }: PinInputProps) => {
    return (
        <PinInput
            autoFocus={true}
            length={length} aria-label="Input the code here" oneTimeCode={false}  {...others} />
    )
}

export { MfaPinInput, LoginPinInput }