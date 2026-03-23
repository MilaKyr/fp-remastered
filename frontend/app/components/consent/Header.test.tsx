import '@testing-library/jest-dom'
import { renderLight, screen, renderDark } from '@/test-utils';
import { ConsentHeader } from './Header';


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


describe('ConsentHeader renders', () => {

    it('renders correctly', () => {

        const { container } = renderLight(
            <ConsentHeader clientLogo={"logo"} clientName={"test"} />)
        expect(container).toMatchSnapshot()
    });

    it('has Noone click logo', () => {
        renderLight(<ConsentHeader clientLogo={"logo"} clientName={"test"} />)
        
        const logo = screen.getByLabelText("Noone.click logo");
        expect(logo).toBeVisible();
    });


    it('has exchange logo', () => {
        renderLight(<ConsentHeader clientLogo={"logo"} clientName={"test"} />)
        
        const logo = screen.getByAltText("exchanges with");
        expect(logo).toBeVisible();
    });


    it('has RPs logo', () => {
        renderLight(<ConsentHeader clientLogo={"logo"} clientName={"TestABC"} />)
        
        const logo = screen.getByAltText("TestABC logo");
        expect(logo).toBeVisible();
    });

})