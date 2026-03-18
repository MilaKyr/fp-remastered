import { Button, FileButton } from "@mantine/core";
import { UseFormReturnType } from "@mantine/form";

const PhotoFieldSecondary = (props: { form?: UseFormReturnType<any>, setFile: (file: File | null) => void, variant?: string }) => (
    <FileButton onChange={props.setFile} accept="image/png,image/jpeg">
        {(props) => <Button {...props} variant="outline">Upload image</Button>}
    </FileButton>
)


export {
    PhotoFieldSecondary
};
