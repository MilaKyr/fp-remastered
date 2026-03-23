import '@testing-library/jest-dom'
import { File } from './Files';
import { renderLight, screen } from '@/test-utils';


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


describe('File renders', () => {
    it('renders correctly', () => {
        const { container } = renderLight(<File file={null} setFile={() => {}} error={false} label="label" />)
        expect(container).toMatchSnapshot()
    });

    it(' has a download icon', () => {
        renderLight(<File file={null} setFile={() => {}} error={false} label="label" />)
    
        const icon = screen.getByLabelText('Download file');
    
        expect(icon).toBeVisible();
    
      })

      it(' has an upload icon', () => {
        renderLight(<File file={null} setFile={() => {}} error={false} label="label" />)
    
        const icon = screen.getByLabelText('Upload file');
    
        expect(icon).toBeVisible();
    
      })

      it(' has file size', () => {
        renderLight(<File file={null} setFile={() => {}} error={false} label="label" />)
    
        const icon = screen.getByText('25MB max');
    
        expect(icon).toBeVisible();
    
      })

      it('has input label', () => {
        renderLight(<File file={null} setFile={() => {}} error={false} label="Test label" />)
    
        const text = screen.getByText('Test label');
    
        expect(text).toBeVisible();
    
      })
})