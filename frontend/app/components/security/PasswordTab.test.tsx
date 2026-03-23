import '@testing-library/jest-dom'
import { renderLight, renderDark, screen, act, } from '../../../test-utils';
import PasswordTab from "./PasswordTab";


jest.mock("next/navigation", () => ({
    useRouter() {
        return {
            prefetch: () => null
        };
    },
    useSearchParams() {
        return {
            get: () => null
        };
    }
}));




describe('ProfilePreview component', () => {

    it('renders correctly', () => {
        const { container } = renderLight( <PasswordTab />)
        expect(container).toMatchSnapshot()
    });


    it('has information icon', () => {
        renderLight( <PasswordTab />)
        const icon = screen.getByLabelText("Information icon")
        expect(icon).toBeVisible()
    });

    it('has warning title', () => {
        renderLight( <PasswordTab />)
        const button = screen.getByText("Warning")
        expect(button).toBeVisible()
    });

    it('has min char length', () => {
        renderLight( <PasswordTab />)
        const button = screen.getAllByText("Minimum 16 characters")
        for (var i=0; i<button.length; i++) {
            expect(button[i]).toBeVisible()
        }
    });

})
