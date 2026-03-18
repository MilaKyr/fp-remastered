import '@testing-library/jest-dom'
import { renderLight, renderDark, screen } from '../../test-utils';
import { UploadAvatar } from './DropZoneAvatar';

describe('UploadAvatar component', () => {
  it('renders on ligh', () => {
    renderLight(<UploadAvatar  initial="a"/>);

    const component = screen.getByAltText('Avatar');
    expect(component).toBeVisible()
  })
})

describe('UploadAvatar component', () => {
  it('renders on dark', () => {
    
    renderDark(<UploadAvatar initial="a" />);

    const component = screen.getByAltText('Avatar');
    expect(component).toBeVisible()
  })
})
