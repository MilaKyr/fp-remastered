import '@testing-library/jest-dom'
import BusinessSettings from './page';
import { renderLight, renderDark, screen, act, fireEvent } from '@/test-utils';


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


describe('BusinessSettings', () => {
    it('renders correctly', () => {
        const { container } = renderLight(<BusinessSettings />)
        expect(container).toMatchSnapshot()
    });

    it('has banner visible', () => {
        renderLight(<BusinessSettings />);

        const banner = screen.getByText('Changing email will log you out.');

        expect(banner).toBeVisible()
    });

    it('has button visible', () => {
        renderLight(<BusinessSettings />);

        const btn = screen.getByText('Save');

        expect(btn).toBeVisible()
    });

    it('has fieldset visible', () => {
        renderLight(<BusinessSettings />);

        const fieldset = screen.getByText('Change email');

        expect(fieldset).toBeVisible()
    });

    it('has danger fieldset visible', () => {
        renderLight(<BusinessSettings />);

        const dangerZone = screen.getByText('Danger zone');

        expect(dangerZone).toBeVisible()
    });

    it('has delete account button is visible', () => {
        renderLight(<BusinessSettings />);

        const btn = screen.getByText('Delete account');

        expect(btn).toBeVisible()
    });
    
})