#include "Havok/Base/HavokObject.h"

const nemesis::hkClass* nemesis::HavokObject::GetClass(nemesis::HavokVersion version) const
{
    return nullptr;
}

nemesis::HavokObject::TypeRegistry& nemesis::HavokObject::GetRegistry()
{
    static TypeRegistry registry = []
    {
        TypeRegistry new_registry;
        RegisterAllTypes(new_registry);
        return new_registry;
    }();
    return registry;
}

nemesis::HavokObject::CreationMap& nemesis::HavokObject::GetCreationMap()
{
    return GetRegistry().Creation;
}

nemesis::HavokObject::ClassMap& nemesis::HavokObject::GetClassMap()
{
    return GetRegistry().Classes;
}
