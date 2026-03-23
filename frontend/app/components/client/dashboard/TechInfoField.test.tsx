import '@testing-library/jest-dom'
import { TechInfoField } from './TechInfoField';
import { renderLight, screen, renderDark } from '@/test-utils';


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


describe('TechInfoField renders', () => {
    it('renders correctly', () => {
        const { container } = renderLight(<TechInfoField text={"super-secret"}/>)
        expect(container).toMatchSnapshot()
    });

    it('renders correctly in dark mode', () => {
        const { container } = renderDark(<TechInfoField text={"super-secret"}/>)
        expect(container).toMatchSnapshot()
    });

    it(' has a copy icon', () => {
        renderLight(<TechInfoField text={"super-secret"}/>)
    
        const icon = screen.getByRole('button');
    
        expect(icon).toBeVisible();
    
      })

      it(' has visible text', () => {
        renderLight(<TechInfoField text={"super-secret"}/>)
    
        const icon = screen.getByText('super-secret');
    
        expect(icon).toBeVisible();
    
      })


})