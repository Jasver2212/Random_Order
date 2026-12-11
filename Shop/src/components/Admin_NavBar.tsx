import { Menu } from "lucide-react";

function Admin_NavBar() {
  return (
    <nav className="flex gap-4">
      <div className="w-full h-12 bg-[#7CA982] flex items-center p-4">
        {/* Admin Panel title */}
        <div className="hover:cursor-pointer">
          <a className="text-lg text-[#243E36] hover:text-[#E0EEC6] transition-colors duration-300 ease-in-out font-bold">
            Admin Panel
          </a>
        </div>

        {/* Middle elements */}
        <div className="absolute left-1/2 -translate-x-1/2 *:p-2 hover:cursor-pointer">
          <a className="text-l text-[#243E36] hover:text-[#E0EEC6] translation-colors duration-300 ease-in-out font-bold">
            Add Product
          </a>
          <a className="text-l text-[#243E36] hover:text-[#E0EEC6] translation-colors duration-300 ease-in-out font-bold">
            Delete Product
          </a>
        </div>

        {/* <div>
          <Menu className="color"/>
        </div> */}
      </div>
    </nav>
  );
}

export default Admin_NavBar;
